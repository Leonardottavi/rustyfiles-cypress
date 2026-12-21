# Local development

How a fresh Windows PC builds and tries rustyfiles. The commands are
`discovered, not executed` (2026-12-21). If one stops working, fix this
runbook in the same increment as the change that broke it.

## Prerequisites

- Rust, stable toolchain. `README.md` asks for 1.95 or newer; no manifest or
  toolchain file enforces it.
- Visual Studio Build Tools with the "Desktop development with C++" workload.
- Git on the PATH. The build scripts call it for the version stamp, and Cargo
  fetches Git dependencies through it (`.cargo/config.toml`).
- Network on the first build: some crates come from GitHub
  (`subsystem.build-release`).
- For ARM64 only: `rustup target add aarch64-pc-windows-msvc`, and clang on the
  PATH for `ring`.
- Python 3 for `scripts/*.py`, PowerShell 7 for `scripts/*.ps1` and
  `tools/*.ps1`.

## Setup

```powershell
git clone https://github.com/gelenmedya/rustyfiles
cd rustyfiles
```

There is no other setup step: no database, service, container or secret is
needed to build and run. This plant's own `origin` is a fork; `AGENTS.md`
("Before you write anything") says how to start from today's upstream `main`.

## Run

Always in a copy with its own settings, never on the user's real ones. Paste
the whole block (PowerShell, repository root):

```powershell
$try = "$PWD\target\rf-try"
New-Item -ItemType Directory -Force "$try\config", "$try\scratch" | Out-Null
$env:RUSTYFILES_CONFIG_DIR = "$try\config"
$env:RUSTYFILES_MULTI_INSTANCE = "1"
$env:TMP = $env:TEMP = "$try\scratch"
cargo run -p rf-app --bin rustyfiles -- C:\some\folder
```

- The command and the two `RUSTYFILES_` variables come from `AGENTS.md`. The
  example in `CONTRIBUTING.md` puts the settings in the system temp folder,
  which agents here may not write to, so this block keeps both under `target/`.
- `RUSTYFILES_CONFIG_DIR` also turns off update checks. `RUSTYFILES_MULTI_INSTANCE`
  also turns off the pipes between copies. A feature that needs either cannot
  be tried this way.
- An optimized build that compiles faster than a release:
  `cargo build --profile fast -p rf-app`, giving `target\fast\rustyfiles.exe`
  (`Cargo.toml`, `[profile.fast]`).

## Verify

See `verification.md` for the gate commands.

## Do not run as a test

- `scripts\install.ps1`: installs for the real user, stops every running
  rustyfiles, and with `-Default` takes over folder opening in the registry.
- `tools\ui.ps1`, `tools\run-shot.ps1`, `tools\hybrid-bench.ps1`: drive the real
  desktop. `hybrid-bench.ps1` also writes to the system temp folder unless
  `-OutDir` is given, and `run-shot.ps1` sets no separate settings folder.
- `cargo run -p rf-win --example <name>`: several act on the real desktop or
  write logs to the temp folder. Read the example's header first.
- Anything that ends `explorer.exe`, changes the shell in the registry or asks
  for administrator rights (`AGENTS.md`).

## Other platforms

- macOS: `macos/build.sh [debug|release]`, on a Mac only, output
  `macos/build/rustyfiles.app`. `crates/rf-mac` is outside the workspace, so a
  Windows build does not show that a shared type change broke it.
- Linux packages: `packaging/linux/build-deb.sh`, `build-appimage.sh`,
  `build-rpm.sh`, on Linux.
- Details: `subsystem.cross-platform`.

## CYPRESS tools on Windows

The scripts in `docs/graph/` come from the CYPRESS seed, version 12.0.0. These
limits were seen on this Windows PC on 2026-12-21. Leave the placed scripts as
they are: the fixes belong in the seed (`plans/harvest-candidates.md`).

- **Text encoding.** Set `PYTHONUTF8=1` before running them. Without it,
  `graph-lint.py --show` can stop with a `UnicodeEncodeError`.
- **No source index.** `source-index.py` stops because Python on Windows has no
  `os.O_NOFOLLOW`. Search the code instead.
- **No code anchor.** `code-anchor.py --record` refuses for a related reason, so
  a new session is not told which code changed since the graph was written.
  Check a fact against the source before relying on it. The session ledger of
  `.claude/route-hook.py` is off too.
- **Short task lines.** The router needs two telling words, and `add` and `new`
  do not count. "Add a new setting", "add a new dependency" and "add a theme"
  load nothing. "Add a cargo dependency" works. Otherwise open `index.md`.
- **Placing a corpus page.** From a seed checkout with Windows line endings, the
  installer refuses a skill page ("no node frontmatter"), and after placing a
  page it can leave invalid JSON in `.cypress/seed.json`. Install from a copy
  with LF endings, made with `git archive`, and check that the file still parses.
- **Readiness check.** The seed's `tools/graft-ready.py` compares line endings as
  well as content. With a CRLF seed checkout, or CRLF working copies of
  `graph-lint.py`, `grill-lint.py` and `spec-lint.py`, it reports differences
  where the content is the same.

## Troubleshooting

- A `--locked` command says the lock file must be updated: a dependency changed
  without its `Cargo.lock`. Commit the lock with the change (`AGENTS.md`).
- A new text shows in English in every language: `_source.json` is behind. The
  `i18n-source` gate confirms it and changes nothing. The update is the
  maintainer's (`subsystem.interface-texts`).
