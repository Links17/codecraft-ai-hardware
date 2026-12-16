---
name: codecraft-development-setup
description: Set up a trusted ESP-IDF Lite profile or activate the exact Full toolchain declared by a hardware Target.
---

# Setup

Start from the user's repository or application workspace, outside this Skill's
installation directory. For signed Lite creation without a checkout, use the
develop workflow first. Read the selected workspace's AGENTS.md and
`docs/development/application-workflow.md` for workspace and task routing.
When installed elsewhere, resolve links below from the matching Skill path in
that workspace. If the workspace is unavailable, ask for its location and
continue independent work that does not depend on it.

## ESP-IDF Lite

For new ESP-IDF projects, check the reference AGENTS.md first-run instructions
before installing a global CLI or Full SDK. For an eligible pinned Release kit,
download and verify it as directed there. Use its bundled executable and the
[offline kit workflow](../../docs/development/application-workflow.md#use-a-verified-offline-kit).
Only list profiles for setup or planning. The first start compiles.

For a configured registry, follow the
[signed template workflow](../../docs/development/application-workflow.md#esp-idf-lite)
when requested or appropriate. Reuse the user's trust file or
`CODECRAFT_LITE_CONFIG`. Without trusted configuration, skip registry access.
Use the same trusted CLI for listing, creation and builds. For a later offline
creation, `codecraft lite registry fetch --config <file> --target <id> --example <name>`
with the exact `--variant` when applicable prepares the cache. Use `--offline`
on registry commands and Lite creation when limited to that cache.

`new --backend lite` installs and locks the matching package. If
`codecraft.lock` already has `resolved_toolchain.backend` set to `lite`,
verify the project and proceed to the build workflow. Skip Full SDK setup
and `doctor`. Do not refresh the toolchain lock or fetch again for edits.

For a supplied offline kit, use the same kit workflow with a writable copy,
a trusted CLI and an independently obtained SHA-256 digest of `kit.json`.

For a supplied local archive and matching existing export, plan with
`codecraft setup --backend lite --plan --archive <file> --sha256 <trusted-pin>`.
For a delta add `--base <matching-installed-base>`. Review the plan and its
`data.plan_sha256`, then run
`codecraft setup --backend lite --apply --plan-sha256 <reviewed-digest>`
and select the package with `codecraft lock-project . --toolchain --backend lite`.

## Full toolchain

Read target.json for the exact toolchain and its source. Check `codecraft --help`: when
`doctor` is available, run `codecraft doctor --target <id>` from the selected
repository/application before changing the environment. Reuse an already matching
installation and activate it in the shell that will build. The published v0.5.0
CLI lacks doctor; use the native version checks below without requiring an upgrade.
Doctor only inspects the active environment; it never installs tools or updates locks.
For ESP-IDF, activate the declared installation and verify idf.py --version. Linux source validation needs Python 3 and dtc. Arduino needs the declared FQBN and exact core/library versions. Preserve other toolchains; install missing prerequisites within authorization and report unresolved dependencies.

Commands use `codecraft <command>` from the selected repository or application root.
Read that workspace's AGENTS.md before acting.

For an explicit SenseCraft CLI setup request or a task needing SenseCraft platform operations, follow [external tool setup](../../docs/development/application-workflow.md). Use the official published npm package and the matching bundled Skill. Verify the actual executable version and offline help; keep authentication and API implementation upstream. Native toolchain setup does not require SenseCraft login or a cloud call.
