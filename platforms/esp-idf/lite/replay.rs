//! No shell, PATH lookup, Python, CMake or network on the consumer.
use super::{binary, convert, headers, ldgen, link, Profile};
use crate::util::*;
use anyhow::{ensure, Context, Result};
use serde_json::json;
use std::{env, fs, path::Path, process::Command, time::Instant};

fn path_text(path: &Path) -> Result<String> {
    let path = path
        .to_str()
        .context("Expected UTF-8 path")?
        .replace('\\', "/");
    #[cfg(windows)]
    let path = path.strip_prefix("//?/").unwrap_or(&path).to_owned();
    ensure!(
        !path.contains(['{', '}', ',', '\n', '\r', '=']),
        "Ambiguous compiler path: {path}"
    );
    Ok(path)
}

fn tool(compiler: &Path, build: &Path, name: &str, args: &[String]) -> Result<()> {
    let bin = compiler.join("bin");
    let mut cmd = Command::new(bin.join(format!(
        "xtensa-esp32s3-elf-{name}{}",
        env::consts::EXE_SUFFIX
    )));
    cmd.current_dir(build)
        .env_clear()
        .env("PATH", &bin)
        .env("LC_ALL", "C");
    for key in ["SystemRoot", "WINDIR", "TMPDIR", "TEMP", "TMP"] {
        if let Some(v) = env::var_os(key) {
            cmd.env(key, v);
        }
    }
    let out = cmd
        .args(args)
        .output()
        .with_context(|| format!("Run staged {name}"))?;
    ensure!(
        out.status.success(),
        "Lite {name} failed ({}): {}",
        out.status,
        String::from_utf8_lossy(&out.stderr[..out.stderr.len().min(8192)])
    );
    Ok(())
}

// GCC writes a Make rule. Read all actual includes, including system headers,
// and require them to be part of the locked package or the staged source.
fn dependencies(build: &Path, package: &Path, source: &Path) -> Result<()> {
    let dep = fs::read_to_string(build.join("main.d"))?
        .replace("\\\r\n", " ")
        .replace("\\\n", " ");
    let rule = dep
        .strip_prefix("main:")
        .context("Invalid GCC dependency rule")?;
    let mut seen = false;
    for file in shlex::split(rule).context("Invalid include path")? {
        let actual = build
            .join(&file)
            .canonicalize()
            .with_context(|| format!("Missing included file {file}"))?;
        if actual == source {
            seen = true;
            continue;
        }
        ensure!(
            actual.starts_with(package) || actual.starts_with(build.join("config")),
            "Header outside the Lite profile: {file}"
        );
    }
    ensure!(seen, "Missing main.c in compiler dependency list");
    Ok(())
}

pub(super) fn compile(
    profile: &Profile,
    package: &Path,
    manifest: &J,
    work: &Path,
    timings: &mut J,
) -> Result<J> {
    let t = Instant::now();
    let ex = profile.example;
    let work = work.canonicalize()?;
    let package = package.canonicalize()?;
    let compiler = package.join("compiler");
    let build = work.join("build");
    let source = work.join("main.c");
    let obj_path = build.join("main.c.obj");
    let recipe = &manifest["recipe"];
    let compile = strings(&recipe["compile"])?;
    let link = strings(&recipe["link"])?;
    let image = strings(&recipe["image"])?;
    headers::validate(&compile)?;
    link::validate(&link, ex)?;
    let vars = [
        ("{BUILD}", path_text(&build)?),
        ("{SOURCE}", path_text(&source)?),
        ("{OBJECT}", path_text(&obj_path)?),
        ("{SDK}", path_text(&package.join("sdk"))?),
        ("{PROJECT}", path_text(&package.join("project"))?),
        ("{TOOLCHAIN}", path_text(&compiler)?),
    ];
    let expand = |args: Vec<String>| {
        args.into_iter()
            .map(|arg| {
                vars.iter()
                    .fold(arg, |a, (key, value)| a.replace(key, value))
            })
            .collect::<Vec<_>>()
    };
    fs::create_dir_all(build.join("esp-idf/main"))?;
    for (path, record) in obj(&manifest["tree"])? {
        if !path.starts_with("build/") {
            continue;
        }
        let input = safe(&package, path)?;
        let out = work.join(path);
        fs::create_dir_all(out.parent().context("Missing destination")?)?;
        fs::copy(input, &out)?;
        ensure!(
            digest(&out)? == record["sha256"],
            "Staged input changed: {path}"
        );
    }
    fs::copy(&profile.source, &source)?;
    ensure!(
        digest(&source)? == profile.source_hash,
        "Staged application differs from lock"
    );
    // Reject inconsistent image settings before running any staged tools.
    // Conversion rechecks the layout after linking, before creating the BIN.
    binary::check_build(&build, ex, &image)?;
    let mut args = expand(compile);
    args.extend(["-MD", "-MT", "main", "-MF", "main.d"].map(str::to_owned));
    timings["stage"] = json!(t.elapsed().as_millis());
    let t = Instant::now();
    tool(&compiler, &build, "gcc", &args)?;
    dependencies(&build, &package, &source)?;
    let archive = "esp-idf/main/libmain.a";
    tool(
        &compiler,
        &build,
        "ar",
        &["qc", archive, "main.c.obj"].map(str::to_owned),
    )?;
    tool(&compiler, &build, "ranlib", &[archive.to_owned()])?;
    timings["compile"] = json!(t.elapsed().as_millis());
    let t = Instant::now();
    ldgen::generate(&package, &build, &compiler)?;
    timings["ldgen"] = json!(t.elapsed().as_millis());
    let t = Instant::now();
    tool(&compiler, &build, "g++", &expand(link))?;
    timings["link"] = json!(t.elapsed().as_millis());
    let t = Instant::now();
    convert::convert(&build, ex, &image)?;
    let result = binary::verify(&build, ex)?;
    timings["image"] = json!(t.elapsed().as_millis());
    Ok(result)
}
