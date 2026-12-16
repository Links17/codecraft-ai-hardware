---
name: codecraft-development-lite-package
description: Prepare or audit ESP-IDF Lite distribution artifacts for CodeCraft contributors. Use for board kit production, ZIP checks, registry staging, signing and offline acceptance.
---

# Package ESP-IDF Lite for contributors

Work from the selected CodeCraft reference checkout or a supplied release
candidate. Resolve the links below inside this Skill. For ordinary app setup
or edits, follow the application's AGENTS.md and development workflows.

Identify the requested output, native host OS and architecture, Target,
examples, explicit variants and source revision. Separate macOS arm64 and
Windows x64 artifacts and results. Use a trusted `codecraft` executable
whose SHA-256 matches the producer's. A matching version string alone is
insufficient. Keep work in fresh private paths outside versioned source.

- **Produce a board kit** from the reference checkout with the
  [native comparison procedure](references/producer.md). Check the full
  Target selection and compare each original and edited application BIN.
- **Audit a supplied Kit v2 or make an offline ZIP** with the
  [kit checks](references/producer.md#verify-the-kit-and-zip). Start with
  an independently trusted catalog digest. Preserve the pristine kit.
  Inspection and packaging alone require no ESP-IDF installation or build.
- **Stage or authenticate a registry** with the
  [registry procedure](references/registry.md). Local staging produces an
  unsigned candidate. Only sign with authority for the specific release
  and key. Use a local source and separate private cache for acceptance.

Check the exit code and individual results at every step. On disagreement,
preserve inputs and sanitized diagnostics, diagnose through
`codecraft-development-debug` and stop the affected release step.
Never replace a trusted pin with a value from a failing download, lower a
generation floor, weaken a budget or silently switch to Full.

Report the host, CLI digest, source and toolchain, expected and actual
cases, artifacts and digests, byte counts and failed or untested checks.
Distinguish fresh builds, resumed data, integrity checks, signature checks
and offline replay. Keep physical verification `not_run` unless separately
observed on the identified revision. Packaging grants no permission to
publish, dispatch CI, upload, flash or change Git history.
