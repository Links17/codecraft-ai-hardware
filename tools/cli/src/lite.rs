//! Experimental opt-in replay. This never resolves or installs an SDK implicitly.
use crate::{
    catalog::Catalog, firmware, lite_bundle, lite_index, lite_metrics, lite_setup, platform,
    project, util::*,
};
use anyhow::{ensure, Context, Result};
use clap::Subcommand;
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

#[derive(Subcommand)]
pub enum Command {
    /// Inspect declared eligibility in the repository, independent of release availability.
    Candidates {
        #[arg(long)]
        target: Option<String>,
    },
    /// Prepare or consume a signed, host-specific Lite registry.
    Registry {
        #[command(subcommand)]
        command: crate::lite_registry::Command,
    },
    /// Create, inspect or start a pinned offline kit.
    Kit {
        #[command(subcommand)]
        command: crate::lite_kit::Command,
    },
    /// Summarize an existing Watcher log without connecting to a device.
    Diagnostics {
        #[arg(long)]
        input: PathBuf,
    },
    /// Capture and prove an SDK profile from a locked, successful native build.
    Capture {
        project: PathBuf,
        #[arg(long)]
        output: PathBuf,
    },
    /// Compile the locked application offline with an explicitly pinned profile.
    Build {
        project: PathBuf,
        #[arg(long)]
        package: PathBuf,
        #[arg(long)]
        sha256: String,
    },
    /// Compress a local tree, optionally relative to an installed base.
    Pack {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        base: Option<PathBuf>,
    },
    /// Verify a local archive and install it in a new directory.
    Install {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        base: Option<PathBuf>,
        #[arg(long)]
        sha256: String,
    },
    /// Create a detached signature for a local index.
    Sign {
        #[arg(long)]
        index: PathBuf,
        #[arg(long)]
        key: PathBuf,
        #[arg(long)]
        output: PathBuf,
    },
    /// Authenticate a local index using a pinned key and generation floor.
    VerifyIndex {
        #[arg(long)]
        index: PathBuf,
        #[arg(long)]
        signature: PathBuf,
        #[arg(long)]
        public_key: String,
        #[arg(long)]
        min_generation: u64,
    },
    /// Summarize measured samples without promoting hardware evidence.
    Report {
        #[arg(long)]
        input: PathBuf,
    },
}

impl Command {
    pub fn run(self, root: &Path) -> Result<J> {
        match self {
            Self::Candidates { target } => crate::lite_candidates::list(root, target.as_deref()),
            Self::Registry { command } => command.run(),
            Self::Kit { command } => command.run(),
            Self::Diagnostics { input } => platform::lite_diagnostics::analyze(&input),
            Self::Pack {
                input,
                output,
                base,
            } => lite_bundle::pack(&input, &output, base.as_deref()),
            Self::Install {
                input,
                output,
                base,
                sha256,
            } => lite_bundle::install(&input, &output, base.as_deref(), &sha256),
            Self::Sign { index, key, output } => lite_index::sign(&index, &key, &output),
            Self::VerifyIndex {
                index,
                signature,
                public_key,
                min_generation,
            } => lite_index::verify(&index, &signature, &public_key, min_generation),
            Self::Report { input } => lite_metrics::report(&input),
            Self::Capture { project, output } => capture(&project.canonicalize()?, &output),
            Self::Build {
                project,
                package,
                sha256,
            } => build(&project.canonicalize()?, &package, &sha256, None),
        }
    }
}

// The absence of a hardware choice is an explicit null. JSON indexing would
// otherwise silently accept a missing field as a match for that selection.
fn variant(profile: &J) -> Result<Option<&str>> {
    match profile.get("variant") {
        Some(J::Null) => Ok(None),
        Some(J::String(v)) if !v.is_empty() => Ok(Some(v)),
        _ => anyhow::bail!("Expected an explicit Lite variant or null"),
    }
}

pub(crate) fn check_profile(data: &J, expected: &J) -> Result<()> {
    for field in ["target", "example"] {
        ensure!(
            expected[field].as_str().is_some_and(|v| !v.is_empty())
                && data[field] == expected[field],
            "Lite profile {field} mismatch"
        );
    }
    ensure!(
        variant(data)? == variant(expected)?,
        "Lite profile variant mismatch"
    );
    Ok(())
}

/// Setup adds paths, sizes and expiry to the inspected toolchain. Compare
/// every field of the selection without copying those extras into the lock.
pub(crate) fn check_selection(selected: &J, reviewed: &J) -> Result<()> {
    check_profile(reviewed, selected)?;
    ensure!(
        obj(selected)?
            .iter()
            .all(|(k, v)| reviewed.get(k) == Some(v)),
        "Lite toolchain differs from the reviewed setup plan"
    );
    Ok(())
}

fn case_name(lock: &J) -> Result<String> {
    let mut name = format!("{}/{}", s(&lock["target"])?, s(&lock["example"])?);
    if let Some(v) = variant(lock)? {
        name.push('/');
        name.push_str(v);
    }
    Ok(name)
}

pub(crate) fn checked_lock(root: &Path) -> Result<J> {
    let lock = read(&root.join("codecraft.lock"))?;
    let check = project::verify(root)?;
    ensure!(
        check["status"] == "passed" && check["source_digest"] == lock["source_digest"],
        "Source differs from lock. Review edits and run lock-project."
    );
    ensure!(
        check["cli_changed"] == false,
        "CLI changed. Review and relock the project."
    );
    Ok(lock)
}

fn capture(root: &Path, output: &Path) -> Result<J> {
    let lock = checked_lock(root)?;
    let tid = s(&lock["target"])?;
    let _guard = firmware::guard(root, tid)?;
    let receipt = read(&root.join(".codecraft/build-receipt.json"))
        .context("Successful native build receipt required")?;
    ensure!(
        receipt["schema_version"] == 2
            && receipt["operation"] == "build"
            && receipt["ok"] == true
            && receipt["target"] == tid
            && receipt["project_source_digest"] == lock["source_digest"]
            && receipt["resolved_toolchain"] == lock["resolved_toolchain"]
            && receipt["results"]
                .as_array()
                .is_some_and(|rows| rows.len() == 1)
            && receipt["results"][0]["name"] == case_name(&lock)?
            && receipt["results"][0]["status"] == "passed",
        "Stale or unsuccessful native build receipt"
    );
    let catalog = Catalog::load(root)?;
    let t = catalog.target(tid)?;
    let ex = s(&lock["example"])?;
    let variant = variant(&lock)?;
    let native = firmware::check(&catalog, t, ex, variant)?;
    check_profile(&native, &lock)?;
    ensure!(
        native["toolchain"] == lock["resolved_toolchain"],
        "Native receipt differs from locked tools"
    );
    let output = std::env::current_dir()?.join(output);
    let parent = output
        .parent()
        .context("Expected output directory")?
        .canonicalize()?;
    ensure!(
        !parent.starts_with(root) && !output.try_exists()? && !output.is_symlink(),
        "Use a new package directory outside the application"
    );
    let stage = tempfile::tempdir_in(&parent)?;
    let mut result =
        platform::adapter(s(&t["platform"])?)?.lite_capture(root, &lock, stage.path())?;
    check_profile(&result, &lock)?;
    ensure!(
        checked_lock(root)? == lock && firmware::check(&catalog, t, ex, variant)? == native,
        "Native inputs changed during capture"
    );
    ensure!(
        !output.try_exists()? && !output.is_symlink(),
        "Package output already exists"
    );
    tempfile::TempPath::try_from_path(stage.path())?.persist_noclobber(&output)?;
    result["package"] = json!(output);
    Ok(result)
}

fn build(root: &Path, package: &Path, pin: &str, expected: Option<&J>) -> Result<J> {
    let start = Instant::now();
    ensure!(
        root.join("codecraft.lock").is_file(),
        "Expected a locked application"
    );
    let initial = read(&root.join("codecraft.lock"));
    let tid = initial
        .as_ref()
        .ok()
        .and_then(|lock| lock["target"].as_str())
        .unwrap_or("invalid-project");
    let state = root.join(".codecraft");
    ensure!(!state.is_symlink(), "Invalid work directory");
    let _guard = firmware::guard(root, tid)?;
    let receipt = state.join("lite-receipt.json");
    ensure!(!receipt.is_symlink(), "Invalid receipt path");
    let mut previous = read(&receipt).unwrap_or(J::Null);
    let last = read(&state.join("build-attempt.json")).unwrap_or(J::Null);
    if last["backend"] != "lite"
        || !last["pid"].is_u64()
        || !last["time"].is_string()
        || last != previous["attempt"]
    {
        previous = J::Null;
    }
    // Invalidate the old attempt even when preflight fails. Replace each file
    // atomically so a hard link cannot redirect a write to a sibling project.
    let attempt = json!({"backend":"lite","pid":std::process::id(),"time":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos().to_string()});
    let attempt_path = state.join("build-attempt.json");
    let pending = json!({"status":"not_run","reason":"New Lite build requested"});
    lite_setup::publish(&receipt, &pending)?;
    lite_setup::publish(&attempt_path, &attempt)?;
    let full = state.join("build-receipt.json");
    if full.try_exists()? {
        lite_setup::publish(&full, &pending)?;
    }
    let lock = checked_lock(root)?;
    ensure!(
        initial? == lock && expected.is_none_or(|v| v == &lock),
        "Project lock changed during preflight"
    );
    let catalog = Catalog::load(root)?;
    let t = catalog.target(s(&lock["target"])?)?;
    let adapter = platform::adapter(s(&t["platform"])?)?;
    let selected = &lock["resolved_toolchain"];
    if selected["backend"] == "lite" {
        check_profile(selected, &lock)?;
        ensure!(
            selected["manifest_sha256"] == pin,
            "Lite manifest differs from the selected toolchain"
        );
    }
    let mut data = adapter.lite_build(root, &lock, package, pin, &previous)?;
    check_profile(&data, &lock)?;
    ensure!(
        checked_lock(root)? == lock && read(&attempt_path)? == attempt,
        "Project, CLI or attempt changed during Lite build"
    );
    data["name"] = json!(case_name(&lock)?);
    data["attempt"] = attempt;
    data["duration_ms"] = json!(start.elapsed().as_millis());
    lite_setup::publish(&receipt, &data)?;
    Ok(data)
}

pub(crate) fn inspect(root: &Path, package: &Path, pin: &str) -> Result<J> {
    inspect_profile(root, package, pin, false)
}

pub(crate) fn inspect_original(root: &Path, package: &Path, pin: &str) -> Result<J> {
    inspect_profile(root, package, pin, true)
}

fn inspect_profile(root: &Path, package: &Path, pin: &str, original: bool) -> Result<J> {
    let lock = checked_lock(root)?;
    let catalog = Catalog::load(root)?;
    let target = catalog.target(s(&lock["target"])?)?;
    let data = platform::adapter(s(&target["platform"])?)?
        .lite_inspect(root, &lock, package, pin, original)?;
    check_profile(&data, &lock)?;
    ensure!(
        data["backend"] == "lite" && data["status"] == "passed" && data["manifest_sha256"] == pin,
        "Invalid Lite inspection"
    );
    Ok(data)
}

fn installed_path(root: &Path, id: &str) -> Result<PathBuf> {
    ensure!(
        id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid Lite installation identity"
    );
    Ok(root.join(".codecraft/lite-sdk").join(id))
}

/// Resolve the reviewed installation without changing any original import data.
pub fn bind(root: &Path) -> Result<J> {
    bind_reviewed(root, None)
}

/// For an automatic kit start, check the exact preflight state under the same
/// guard that protects publication. A concurrent explicit selection wins.
pub(crate) fn bind_reviewed(root: &Path, expected: Option<(&str, &J)>) -> Result<J> {
    let mut lock = checked_lock(root)?;
    let _guard = firmware::guard(root, s(&lock["target"])?)?;
    let reviewed = lite_setup::reviewed(&root.join(".codecraft/lite-install.json"), true)
        .context("Run codecraft setup --backend lite and apply a reviewed setup plan first")?;
    let id = s(&reviewed["archive_sha256"])?;
    let package = Path::new(s(&reviewed["package"])?);
    ensure!(
        reviewed["schema_version"] == 1
            && reviewed["project"] == json!(root)
            && installed_path(root, id)? == package
            && package.canonicalize()? == package,
        "Lite installation outside the reviewed cache"
    );
    if let Some((lock_pin, plan)) = expected {
        ensure!(
            digest(&root.join("codecraft.lock"))? == lock_pin && &reviewed == plan,
            "Lite kit lock or setup changed during binding"
        );
    }
    let mut selected = inspect(root, package, s(&reviewed["manifest_sha256"])?)?;
    selected["archive_sha256"] = json!(id);
    check_selection(&selected, &reviewed)?;
    ensure!(
        checked_lock(root)? == lock,
        "Project changed during toolchain selection"
    );
    lock["resolved_toolchain"] = selected;
    let staged = tempfile::NamedTempFile::new_in(root.join(".codecraft"))?;
    write(staged.path(), &lock)?;
    staged.persist(root.join("codecraft.lock"))?;
    Ok(lock)
}

pub(crate) fn build_bound(root: &Path, lock: &J) -> Result<J> {
    let selected = &lock["resolved_toolchain"];
    let package = installed_path(root, s(&selected["archive_sha256"])?)?;
    let row = build(root, &package, s(&selected["manifest_sha256"])?, Some(lock))?;
    Ok(
        json!({"schema_version":2,"operation":"build","backend":"lite","ok":true,
        "target":lock["target"],"example":lock["example"],"variant":lock["variant"],
        "project_source_digest":lock["source_digest"],"resolved_toolchain":selected,
        "bin":row["bin"],"image":row["image"],"cache_hit":row["cache_hit"],"timings_ms":row["timings_ms"],
        "results":[row],"device_verification":"not_run"}),
    )
}
