//! Bind the checked application lock to its projected native Target. Never
//! infer a variant from a default, another example or an available build.
use crate::util::*;
use anyhow::{bail, ensure, Context, Result};
use serde_json::json;
use std::path::{Path, PathBuf};

pub(super) struct Profile<'a> {
    pub target: J,
    pub example: &'a str,
    pub variant: Option<&'a str>,
    pub source: PathBuf,
    pub fixed: String,
    pub source_hash: &'a str,
}

fn identifier(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

pub(super) fn check_declaration(declared: &J, example: &str) -> Result<()> {
    // The replay recipe and Xtensa distribution target ESP32-S3.
    // See compiler.rs and the selected target.json toolchain record.
    if declared["name"] != "esp-idf"
        || declared["version"] != super::IDF_VERSION
        || declared["target"] != "esp32s3"
    {
        return Err(unsupported(&format!(
            "This Lite profile requires an ESP-IDF {} target for ESP32-S3",
            super::IDF_VERSION
        )));
    }
    // Match the application's 32-byte image descriptor field and the
    // linker's restricted filename alphabet (binary.rs and link.rs).
    ensure!(
        example.len() < 32 && identifier(example) && !example.contains('-'),
        "Invalid example"
    );
    Ok(())
}

fn locked_file(root: &Path, lock: &J, name: &str) -> Result<PathBuf> {
    let path = safe(root, name)?;
    ensure!(
        path.canonicalize()? == path
            && path.symlink_metadata()?.is_file()
            && lock["files"][name] == lock["dependency_graph"]["files"][name]
            && digest(&path)? == lock["files"][name],
        "Expected a locked regular file at {name}"
    );
    Ok(path)
}

impl<'a> Profile<'a> {
    pub fn new(root: &Path, lock: &'a J) -> Result<Self> {
        let device = s(&lock["target"])?
            .strip_prefix("esp-idf/")
            .filter(|v| identifier(v))
            .ok_or_else(|| unsupported("Lite requires an esp-idf/<device> Target"))?;
        let declared = &lock["declared_toolchain"];
        let example = s(&lock["example"])?;
        check_declaration(declared, example)?;
        let variant = match lock.get("variant") {
            Some(J::Null) => None,
            Some(J::String(v)) if identifier(v) => Some(v.as_str()),
            _ => bail!("Invalid or missing locked variant"),
        };
        let root = root.canonicalize()?;
        let base = format!("devices/{device}/targets");
        let target = read(&locked_file(&root, lock, &format!("{base}/target.json"))?)?;
        let variants = obj(&target["variants"])?;
        let selection_matches = match variant {
            Some(v) => {
                variants.len() == 1
                    && variants.contains_key(v)
                    && target["selected_variant"] == v
                    && target["default_variant"] == v
            }
            None => {
                variants.is_empty()
                    && target.get("selected_variant").is_none()
                    && target.get("default_variant").is_none()
            }
        };
        ensure!(
            target["id"] == lock["target"]
                && target["platform"] == "esp-idf"
                && target["device"] == device
                && target["path"] == base
                && target["examples"] == json!([example])
                && &target["toolchain"] == declared
                && selection_matches,
            "Lite Target, example, variant or toolchain differs from lock"
        );
        // Only this translation unit may change between capture and replay.
        let name = format!("{base}/examples/{example}/main/main.c");
        let source = locked_file(&root, lock, &name)?;
        let mut graph = lock["dependency_graph"].clone();
        let mut files = lock["files"].clone();
        graph["files"][&name] = J::Null;
        files[&name] = J::Null;
        Ok(Self {
            target,
            example,
            variant,
            source,
            source_hash: s(&lock["files"][&name])?,
            fixed: identity(&json!([graph, files])),
        })
    }

    pub fn project(&self) -> Result<&Path> {
        self.source
            .parent()
            .and_then(Path::parent)
            .context("Missing native project")
    }

    pub fn build_dir(&self, root: &Path) -> Result<PathBuf> {
        // Match EspIdf::build_probed, including the optional variant suffix.
        let mut build = root
            .canonicalize()?
            .join(".codecraft/builds")
            .join(s(&self.target["device"])?)
            .join(self.example);
        if let Some(v) = self.variant {
            build.push(v);
        }
        ensure!(
            build.is_dir() && build.canonicalize()? == build,
            "Missing or redirected native build for the selected Lite profile"
        );
        Ok(build)
    }
}
