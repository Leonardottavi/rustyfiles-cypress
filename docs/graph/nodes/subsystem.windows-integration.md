---
id: subsystem.windows-integration
tier: 2
kind: subsystem
title: windows-integration — rf-win, rf-startup and rf-glass, everything that calls Windows
repo: crates/rf-win
owns:
  - windows-integration.menu
  - windows-integration.crate-split
  - windows-integration.threading
  - windows-integration.shared-source
requires:
  - expertise.windows-platform
peers:
  - subsystem.process-boundaries
  - subsystem.app-features
  - subsystem.cross-platform
  - domain.file-management
  - domain.shell-integration
  - crosscut.data-integrity
  - crosscut.trust-boundaries
  - expertise.windows-rs
libraries:
  - windows-rs
artifacts:
  - architecture/windows-platform.md
  - api/local-ipc.md
  - decisions/adr-0003-static-c-runtime.md
load_when:
  - "rf-win, rf-glass, rf-startup, Win32 call, COM call"
  - "shell thread, STA, apartment, message pump"
  - "context menu, shell extension, thumbnail, preview handler, drag and drop, file clipboard"
  - "name index, USN journal, file table, Windows Search"
  - "glass backdrop, screen capture, DirectComposition"
  - "start-up programs, Run key, RunOnce, StartupApproved"
  - "FTP, SFTP, SFTP folder, FTP place, network place, weather request"
est_tokens: 1300
---

# windows-integration

## What this is

The Windows layer. `rf-win` makes the Win32, COM and WinRT calls; `rf-startup` decides what runs at
sign-in and calls nothing itself; `rf-glass` draws the live glass behind windows. Rules that need no
Windows live in `rf-core`.

## What you must know

**Every rf-win function may block** (`crates/rf-win/src/lib.rs:1-3`). Never call one from the UI
thread.

**Shell calls have their own threads** (`sta.rs`). Each is a single-threaded apartment with a message
pump and a hidden owner window, started on first use: general shell, drag, preview, clipboard, menus.
Use `sta::run*` or `sta::call`; do not start a COM apartment beside them. The first use of a thread
makes the caller wait for its start.

**The shell engine needs a shell.** `IFileOperation` never finishes without a shell window, so every
engine call goes through `engine_guard::plan`. The routing table is `domain.file-management`.

**Third-party code runs in this process.** Context-menu handlers load in-process, and every loaded
module is pinned because unloading one crashed the app (`extpin.rs`, issues 396 and 605). Preview
handlers start out-of-process, with an in-process fallback (`preview_host.rs:1167`). Shell pictures
have a time limit of 8 s (`thumb_limit.rs`).

**The split is for reuse.** `rf-startup` has no dependencies and works over traits; `rf-win/src/startup`
supplies the real machine.

**Some files are compiled into other crates** by `#[path]`. A new `crate::` use or dependency in one
of them breaks that crate, and a change reaches its binary.

| File in `crates/rf-win/src` | Also compiled into |
|---|---|
| `mft.rs` | `rf-elevate` (runs as administrator) |
| `default_fm_undo.rs`, `dialog_reg.rs` | `rf-launcher` (`rustyfiles-open`) |
| `sftp.rs`, `tr.rs`, `docs/`, `search/matcher.rs` | `rf-linux` |

A new `rf_win::` item used by rf-app also needs a twin in `crates/rf-linux`
(`cross-platform.shared-type-rule` in `subsystem.cross-platform`).

## Sharp edges

All 2026-12-21, from static reading, not reproduced.

- Release builds use `panic = "abort"`: rf-glass's panic catch works in debug and test only, and
  `catch_unwind` around a decoder catches nothing.
- `rotate.rs` can lose a picture: `crosscut.data-integrity`, "Sharp edges".
- A low-level keyboard hook callback must not lock, allocate, log or touch COM
  (`winkey/layer.rs:4-7`; a test scans the source). Windows drops a slow hook silently.
- The glass fallback mode hides marked windows from screenshots and screen sharing (`rf-glass/src/lib.rs`).
- Many tests read source files with `include_str!`: a rename or an edited comment can fail them.
- Engine tests skip themselves without a shell window (`engine_guard::not_run_without_shell`), and
  tests that touch the real PC are `#[ignore]`: green does not prove those paths.
- `cargo test -p rf-app -p rf-win -p rf-core` leaves out rf-glass and rf-startup.
- The headers of `rf-startup/src/run.rs` and `startup/system.rs` say the start-up code was never run,
  but `crates/rf-app/src/shell/startup.rs:47` calls it. Trust the code.

## Where the code is

- `crates/rf-win/src/` — flat modules; larger features in folders (`dock/`, `desktop/`, `shellhost/`,
  `trayhost/`, `winkey/`, `switcher/`, `startup/`, `cliphist/`, `snip/`, `search/`)
- `crates/rf-win/examples/` — probes; several act on the real desktop, so read the header first
- `crates/rf-startup/src/`, `crates/rf-glass/src/`

## Leaves

- `architecture/windows-platform.md`: load when you need the Windows versions, what differs by
  architecture, or every place the app writes to the registry and other OS state.
- `api/local-ipc.md`: load when the hand-over, single-instance or state pipe changes.
- `decisions/adr-0003-static-c-runtime.md`: load when linker flags or the C runtime change.

## Neighbours

- `domain.shell-integration`: default file manager, dialogs, shell replacement.
- `domain.file-management` and `crosscut.data-integrity`: before changing a file operation.
- `subsystem.process-boundaries`: the programs that link or compile this code.
- `subsystem.app-features`: the callers.
- `crosscut.trust-boundaries`: pipes, SFTP host keys, registry values another program can touch.
- `subsystem.cross-platform`: rf-linux mirrors this API.
- `expertise.windows-rs`: binding-level COM and `unsafe` rules.
