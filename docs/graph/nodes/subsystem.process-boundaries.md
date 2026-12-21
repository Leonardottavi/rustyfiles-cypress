---
id: subsystem.process-boundaries
tier: 2
kind: subsystem
title: process-boundaries — the dialog DLL, shell guard, elevated helper and launchers beside rustyfiles.exe
repo: crates/rf-dialog
owns:
  - process-boundaries.menu
  - process-boundaries.program-roles
  - process-boundaries.compatibility-rules
  - process-boundaries.dependency-limit
requires:
  - crosscut.trust-boundaries
peers:
  - domain.shell-integration
  - subsystem.app-features
  - subsystem.windows-integration
  - subsystem.build-release
  - expertise.windows-rs
libraries:
  - windows-rs
artifacts:
  - architecture/process-topology.md
  - api/local-ipc.md
  - decisions/adr-0004-own-launcher.md
  - decisions/adr-0005-one-elevated-helper.md
  - decisions/adr-0006-shell-guard-program.md
load_when:
  - "rf-dialog, rf-shellguard, rf-elevate, rf-launcher"
  - "Open/Save dialog DLL, IFileDialog, COM server"
  - "elevated helper, administrator helper, HELPER_VERSION"
  - "shell guard, watchdog, crash loop"
  - "named pipe between processes, pick pipe, process map"
  - "launcher, rustyfiles-open, directlook.exe"
est_tokens: 1800
---

# process-boundaries

## What this is

The code that runs outside `rustyfiles.exe`: a COM DLL inside other people's programs, a watchdog, an
administrator helper and three small starters. Each is small on purpose, because each runs where a
fault is costly.

## What you must know

| Program | Crate | Runs | Job |
|---|---|---|---|
| `rustyfiles_dialog.dll` | `rf-dialog` | inside any app that opens a file dialog | wraps Windows' dialog, asks rustyfiles for the pick |
| `rustyfiles-shellguard.exe` | `rf-shellguard` | as the user's shell, or beside Explorer | starts the shell host, brings Explorer or its taskbar back |
| `rustyfiles-elevated.exe` | `rf-elevate` | as administrator, from Program Files | a fixed list of narrow jobs |
| `rustyfiles-launcher.exe` | `rf-launcher` | at the install root, named `rustyfiles.exe` | `Update.exe start -- <args>` |
| `rustyfiles-open.exe` | `rf-launcher` | outside the Store package | starts the app; undoes registrations after uninstall |
| `directlook.exe` | `rf-launcher` | beside the app | starts `rustyfiles.exe --directlook` |

**Dialog DLL.**
- Any failure to reach the picker shows Windows' own dialog, set up as the app asked. Keep that
  fallback on every new path.
- An old DLL can stay loaded in an app after an update: a new field on the pick request needs
  `#[serde(default)]` (`rf-dialog/src/proto.rs`).
- `UNTOUCHED`, `SHELL` and `HOOKED_BY` list programs that keep Windows' dialog. Each entry rests on a
  crash report; remove none without a reproduction.
- Hold no borrow of `State` across a shell or COM call (`lib.rs:213-218`).
- The DLL never unloads (`DllCanUnloadNow` always answers S_FALSE).

**Elevated helper.**
- A change in the helper raises `HELPER_VERSION` and adds a line to its history
  (`rf-elevate/src/lib.rs:30-38`); otherwise the old Program Files copy stays in use.
- The security rules are in `crosscut.trust-boundaries`.

**Shell guard.**
- `machine` is a pure state machine, tested through `fakes`. Only `win/` changes Windows. Its processes, escape
  event and host link are tested for real, on harmless children and events (`tests/real_*.rs`). One unit test
  writes to the real registry (Sharp edges).
- It deletes the `Shell` value and never writes it.
- An unknown argument is ignored, not fatal: Winlogon must not be left without a shell.
- Crash loop: 3 crashes in 60 s, 2 under 3 s each, or 6 in 10 min bring Explorer back
  (`machine.rs:16-23`).

**Dependency limit.** Guard: std and `windows` only. Helper: plus `rayon`. The reason is written in
each `Cargo.toml`: the less code there, the better. A new dependency here needs a decision record.

## Sharp edges

All 2026-12-21, from static reading, not reproduced.

- Release `panic = "abort"` applies to the DLL: a panic ends the program that hosts it. It also
  defeats `catch_unwind` in `rf-elevate/src/win.rs:449`, whose comment says otherwise.
- `make` patches copies of windows-rs vtables (`rf-dialog/src/lib.rs:242-303`): a `windows` upgrade
  can break it without a compile error.
- `Show` pumps the host's messages while it waits, so the host can re-enter.
- The helper serves one client at a time with no read timeout; only its 60 s idle exit ends a stuck
  client (`win.rs:920-943`).
- The guard's `lib.rs` and `Cargo.toml` say the `Shell` value will point at it "one day". The Settings
  switch writes it now (`crates/rf-win/src/shell_switch.rs:58`).
- Most `win/` files in the guard are marked "NOT RUN by the author"; for the parts the `real_*.rs` tests cover
  that is out of date. Never run the rest (registry, hotkey, taskbar, work area, starting Explorer) in a test or
  a build session; use `--check`, `--dry-run` or `--test-shell`.
- One guard unit test writes to the user's real `HKCU`: `startup_mark_tests` (`win/procs.rs:507`) calls
  `mark_startup_run`, which creates the volatile key `...\Explorer\SessionInfo\<session>\RunStuffHasBeenRun`.
  A signed-in session normally has it already, and it goes with the session.
- `cargo test -p rf-app -p rf-win -p rf-core` skips all four crates.

## Where the code is

- `crates/rf-dialog/src/{lib,ipc,proto}.rs`; registration: `crates/rf-app/src/lib.rs`
  `dialog_registration`, `crates/rf-win/src/dialog_reg.rs`; picker window: `crates/rf-app/src/picker.rs`
- `crates/rf-shellguard/src/{machine,runner,sys,beside,statefile}.rs`, `win/`, `winro.rs`
- `crates/rf-elevate/src/{lib,win,wire}.rs`; client: `crates/rf-app/src/admin_helper.rs`
- `crates/rf-launcher/src/{main,open,directlook}.rs`
- Logs: `%LOCALAPPDATA%\rustyfiles\dialog.log`, `%APPDATA%\rustyfiles\shell-guard.log`; the helper
  writes none.

## Leaves

- `architecture/process-topology.md`: load when you need who starts whom, over which channel and with
  which rights.
- `api/local-ipc.md`: load when a pipe message, event, exit code or helper protocol changes.
- `decisions/adr-0004-own-launcher.md`: load when the launcher or the pack step changes.
- `decisions/adr-0005-one-elevated-helper.md`: load when a job needs administrator rights.
- `decisions/adr-0006-shell-guard-program.md`: load when guard logic or its dependencies change.

## Neighbours

- `domain.shell-integration`: what the user gets from these programs, and the ways back.
- `subsystem.app-features`: the other end of each pipe.
- `subsystem.windows-integration`: `rf-win` files compiled into the helper and the launcher.
- `expertise.windows-rs`: COM and `unsafe` rules; read it before a `windows` upgrade.
- `subsystem.build-release`: signing and packing of these binaries.
