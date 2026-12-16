# Use CodeCraft with a coding agent

Codex, Claude Code, Pi, Cursor, ZCode, WorkBuddy, Muse and other general-purpose agents
use the same CodeCraft development Skills, project files and CLI workflow.
Choose an entry method your client provides. There is no client-specific build
implementation, mandatory plugin, MCP server or subagent arrangement.

For ESP-IDF builds, use the JSON result to inspect each native status, timing,
cache counter and log path. A failure before native dispatch can return
`error.type` and `error.message`. The field meanings and cache controls travel with
exported applications in the [portable build guide](application-workflow.md#esp-idf-incremental-builds-and-agent-diagnostics).

Client experience testing is left to users. This guide supplies common entry
instructions rather than a client certification matrix.

## First run from a repository link

The agent performs these steps. The user can give just a repository URL, a
board and a goal. Preserve the requested owner and the entire branch name,
including slashes. For this preview, a GitHub URL ending in
`/tree/feat/v0.5/upstream-cli-release` selects the following checkout.
Reuse a matching checkout if present. Otherwise clone into a new directory.

```sh
git clone --single-branch --branch feat/v0.5/upstream-cli-release https://github.com/Links17/codecraft-ai-hardware.git
cd codecraft-ai-hardware
git status --short --branch
```

1. Read [README.md](../../README.md) and [AGENTS.md](../../AGENTS.md) in
   that checkout. Ensure the five required Skills are available as described
   [below](#prepare-the-workspace). Use the workspace's guidance even when a
   client has an older installed Skill. Preserve existing applications and
   their locks. Only select an environment for a new application.
2. Identify the device and software stack from [the catalog](../../devices/AGENTS.md).
   Read the selected Device, Target and example requirements. Use an available
   compatible CLI for discovery and context. When there is no CLI yet, start
   from the files, then run discovery and context with the selected CLI.
3. If the user wants a plan first, cover the proposed result, implementation
   options, missing facts and acceptance checks. Ask only questions that affect
   the plan. For a planning-only request, stop here. If setup was also requested,
   prepare the applicable tools below. Present the plan before implementation.
   Never treat a setup request as permission to build, write a device or push.

For a **Watcher desktop weather display**, establish the location, weather
source, update interval and offline behavior. Check the
[display example](../../devices/sensecap-watcher/targets/examples/display_color_bars/main/CMakeLists.txt)
and [BSP selection](../../devices/sensecap-watcher/targets/examples/display_color_bars/bsp.cmake).
An interface prototype using clearly labeled sample data can start with
`display_color_bars`. Live weather requires a data path. Do not promise Wi-Fi,
HTTPS or JSON support from a display profile or substitute simulated readings
for requested live data. If extra dependencies are needed, explain the Full
route before a large installation. Leave unresolved requirements open.

### Select the environment

- Keep an existing application's backend. Honor explicit choices, a supplied
  trusted kit or a [configured signed source](lite-distribution.md#create-an-application).
  Respect offline restrictions. Never retry a failed trust check via another source.
- For a new project, match the host, Target, example, variant, required
  components and output. Prefer a [current local kit](#use-a-current-local-kit)
  when supplied and compatible. A per-board or single-profile kit can suffice.
  Check its bundled CLI's help after verification. A version string alone
  cannot establish which commands the kit supports.
- For an application BIN on macOS arm64, use the [pinned Mac preview](#prepare-the-mac-preview)
  when no other trusted source was selected and the new ESP32-S3 app fits
  an example's captured headers, libraries and single `main/main.c`. No Lite
  keyword, global CLI, Rust, IDF installation or `trust.json` is needed.
  This route downloads one multi-device ZIP and installs only the selected
  profile on first build.
- If the host, Target or scope does not fit, report the reason and explain
  the additional installation size before selecting Full. Follow the
  [normal workflow](application-workflow.md#esp-idf-lite) for an appropriate
  alternative. Preserve a requested Lite selection and any explicit Full
  choice. Other stacks use their own platform guidance.

### Use a current local kit

Use a writable copy of a kit produced with the current source. The old
Mac preview below does **not** provide these flags. Keep the pristine kit
for recovery. Use its independently trusted `kit.json` SHA-256 as `PIN` and
the absolute unpacked kit directory as `KIT`. Verify the archive before
extracting it, then verify `kit.json` and the executable against the trusted
catalog's `cli_sha256` before running it. Stop on a mismatch. Follow the
[offline kit procedure](watcher-lite.md#start-from-an-offline-kit).

```sh
CLI="$KIT/codecraft"
"$CLI" lite kit list --kit "$KIT" --sha256 "$PIN"
"$CLI" setup --help
"$CLI" build-project --help
```

Pick the matching ID in `data.profiles` and set `PROFILE` to that exact ID.
For example, a Sticky display profile can be named `reterminal-sticky--epd_hello`
or `epd_hello`. Read the selected project's AGENTS.md, run discovery and
context with the bundled CLI, and check the captured components against the
goal. Stop before binding the application if the user asked for a plan first.

For an authorized setup, use the pristine project or set `APP` to an
exact copy. The CLI selects the matching profile from the project lock.
This step installs locally without compiling or connecting to a board.

```sh
APP="$KIT/examples/$PROFILE"
"$CLI" setup --project "$APP" --auto --kit "$KIT" --sha256 "$PIN"
"$CLI" verify-project "$APP"
```

Check `data.backend` is `lite`, `data.status` is `passed` and the profile
matches. Report the kit transfer separately from local installation and
cache reuse. When continuing an installed Lite app, `"$CLI" setup --project "$APP" --auto`
checks it offline. Follow the [portable workflow](application-workflow.md#esp-idf-lite)
for supported edits. Run `"$CLI" lock-project "$APP"` after reviewing changes.
Use `"$CLI" build-project "$APP"` for an application BIN. When the user
requests a flashable factory image, use the following command instead.

```sh
"$CLI" build-project "$APP" --firmware factory
```

Require a successful exit, a passed build and `data.firmware.status` of
`passed`. Report `firmware.bin` and `manifest.json` under `data.firmware.path`,
the digest and the write range. A factory image can overwrite persistent
data, including settings. Report hardware testing separately. Never flash
or publish on a build request.

### Prepare the Mac preview

Use this procedure only with a trusted copy of these instructions and the
[Links17 preview](https://github.com/Links17/codecraft-ai-hardware/releases/tag/lite-macos-arm64-preview.1).
It uses a fixed download URL and independent pins from this checkout. The
preview CLI has an ad hoc signature and no Apple notarization. Stop on a
security prompt, download failure or digest mismatch. Report the failed step
and keep system protections enabled.

Run from the reference root. For a cached ZIP, set `ARCHIVE` to its absolute
path to skip the transfer. When offline, never enter the download branch.
Stop if the local archive is missing. This block prepares a fresh workspace
and lists profiles without compiling or modifying the reference checkout.

```sh
(
  set -eu
  test "$(uname -s)" = Darwin && test "$(uname -m)" = arm64 || exit 1
  umask 077
  WORK="$(mktemp -d "$HOME/CodeCraft-Lite.XXXXXX")"
  cd "$WORK"
  if test -n "${ARCHIVE:-}"; then
    cp "$ARCHIVE" kit.zip
  else
    curl -q --fail --location --proto '=https' --proto-redir '=https' --output kit.zip \
      https://github.com/Links17/codecraft-ai-hardware/releases/download/lite-macos-arm64-preview.1/CodeCraft-Lite-macOS-arm64.zip
  fi
  printf '%s  %s\n' 8bef3c29878442567d343b13df12f45d52ece6bf0b2bbc7a5be537a3267f3e6d kit.zip | shasum -a 256 -c -
  unzip -q kit.zip -d kit
  cd kit
  PIN=aaddf86d4d83a05cb49f2e6b45802172621b0b1f1a5d40c88e38d6873138d80c
  printf '%s  %s\n' 716bd27f553ed661c53ecbbf9a5b191e6468db3d35107f08675c996f6b8d85e3 codecraft "$PIN" kit.json | shasum -a 256 -c -
  printf 'KIT=%s\nPIN=%s\n' "$PWD" "$PIN"
  ./codecraft lite kit list --kit . --sha256 "$PIN"
)
```

Set `KIT` and `PIN` to the printed values in the agent's shell. Use the
bundled CLI by absolute path from the reference root. For example, inspect
Watcher without building anything.

```sh
"$KIT/codecraft" discover --platform esp-idf
"$KIT/codecraft" context --target esp-idf/sensecap-watcher --example display_color_bars --task ideate
```

Match the Target, example and variant exactly in `data.profiles`. Read the
selected export's own AGENTS.md and bindings before relying on the pinned
snapshot. Report any mismatch with the requested capabilities. **Stop here
for a plan-first request.** The next command installs the profile and compiles.

### Implement the selected application

These steps apply to the pinned Mac preview. Its bundled CLI builds the
application BIN only on Lite. Use the current local flow above for an
eligible Lite factory image.

When implementation and a build are in scope, use the actual profile ID.
The following example assumes the Watcher display prototype was selected.

```sh
PROFILE=sensecap-watcher--display_color_bars
APP="$KIT/examples/$PROFILE"
"$KIT/codecraft" lite kit start --kit "$KIT" --sha256 "$PIN" --profile "$PROFILE"
"$KIT/codecraft" verify-project "$APP"
```

Check `data.backend` is `lite`, the profile matches and the build status is
`passed`. Keep the complete kit for recovery. For Git tracking, use the
application directory as its own repository. Inspect existing Git state and
ignore rules first. When requested, initialize version control in a fresh
application, record the reviewed baseline and branch before editing. Keep
the SDK, binaries, credentials and neighboring examples out of commits.
Do not change the reference branch or publish the application.

Modify only the existing `main/main.c` in the selected application example.
Review the diff, then relock and rebuild with the same executable.

```sh
"$KIT/codecraft" lock-project "$APP"
"$KIT/codecraft" build-project "$APP"
```

Report the workspace, backend, actual build result and remaining limits.
For subsequent requests reopen `$APP` and use its existing lock. See the
[kit procedure](watcher-lite.md#start-from-an-offline-kit) for more examples.

## Prepare the workspace

For a Full application, open a CodeCraft reference checkout containing the
board catalog. For a signed ESP-IDF Lite template, use the exact trusted CLI
and [registry configuration](lite-distribution.md#create-an-application).
Select the target, example and any required variant before creation. The
signed template does not require a checkout or local IDF installation. For an existing exported application, open that application's root.
For Full, use [CLI installation](rust-cli.md) if CodeCraft is missing. The default installer
selects the latest formal Release, while an explicit version remains available.
Native SDKs are needed when preparing a build, not just to discuss an application.

The required development workflow packages remain develop, setup, build,
device-test and debug under skills/codecraft-development-*. Ideate, discover and
validate support their matching tasks. Follow the workspace's AGENTS.md for
availability and installation requirements. Install complete package directories
using the client's documented mechanism when it supports native Skills. Do not
copy an isolated SKILL.md and assume its workspace references become package-local.

Keep the hardware checkout or exported application accessible separately from
the client's installed Skills. These workflows use existing workspace documents;
they do not bundle a private copy of the board catalog. ReCamera SDK and cloud
capability packages retain their own independent usage instructions.

## Choose an entry method

| Client facility | Entry |
| --- | --- |
| Native Skill discovery | Select codecraft-development-develop, or describe the application task so the client can select it |
| Project instructions or rules | Add a short pointer to the workspace's existing Skill and workflow, using that client's documented rule format |
| Explicit file reading | Give the agent the workspace path and the reusable request below |

These are alternatives, not steps that must all be configured. A client-specific
rule only needs to point to the common workflow. Do not duplicate device facts,
build commands or contribution rules. Preserve existing user instructions; do
not replace a whole rule file to add CodeCraft. No client settings are changed by
reading this guide. Skill names in a request do not imply identical slash-command
or tool syntax across clients.

## Reusable request

Replace the workspace path and application request. For an existing application,
provide its root rather than the original reference checkout.

```text
Use CodeCraft to develop my application in <absolute workspace path>.
Read that workspace's AGENTS.md, then
skills/codecraft-development-develop/SKILL.md and
docs/development/application-workflow.md.
Follow their task routing and read additional guidance only when needed.
Preserve existing project choices, custom rules and my changes.
My application request: <describe the feature or application>.
```

The same text can be used as a project-rule pointer after removing the final
request line. Keep paths relative to the chosen workspace where the client
supports that; otherwise use its explicit absolute path. Do not hardcode the
location of another user's installation.

For example, a new application request can specify a selected E1001 and a desired
display interaction. An existing application request can ask to change a button
handler without reselecting a board. If the board is undecided, state the purpose
and known constraints; unknown accessories or revisions remain unknown.

## Continue development

The [portable application workflow](application-workflow.md) is the shared source
for workspace resolution, device context, application creation, locks, builds and
device-operation boundaries. The agent should reuse the current Target/example,
installed toolchain and task authorization where applicable.

Project intent, reviewed sources and build outputs stay in the existing project
files and records. Switching clients does not require a new profile, schema,
export or lock reset. A new agent can read the same project without the previous
chat transcript. Access to an actual device and a successful physical observation
remain separate from editing or compiling code.

If your client cannot follow a Skill link, point it directly at the corresponding
document in the workspace. If it cannot execute commands, use it for planning or
editing and run the commands in your own terminal; do not report an unexecuted
build as successful. If a specific client integration causes trouble, optionally
report the product/version, environment and concrete issue. There is no required
client test report or compatibility registration before using the workflow.
