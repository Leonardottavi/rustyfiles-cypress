---
id: subsystem.app-features
tier: 2
kind: subsystem
title: app-features — rf-app behaviour (entry modes, operations, search, DirectLook, updates, add-ons, network)
repo: crates/rf-app
owns:
  - app-features.menu
  - app-features.entry-dispatch
  - app-features.operation-flow
  - app-features.outbound-connections
  - app-features.isolation-switches
  - app-features.custom-commands
  - app-features.retry
requires:
  - expertise.rust
peers:
  - subsystem.app-ui
  - subsystem.windows-integration
  - subsystem.process-boundaries
  - subsystem.core-data
  - subsystem.archives
  - subsystem.ferry
  - subsystem.settings
  - domain.file-management
  - crosscut.trust-boundaries
  - crosscut.data-integrity
libraries:
  - velopack
  - ureq
artifacts:
  - api/cli.md
  - api/web-endpoints.md
  - architecture/rustyfiles-web.md
  - legal/user-data-transmission.md
  - decisions/adr-0001-vendored-velopack.md
  - decisions/adr-0002-ring-not-aws-lc.md
  - specs/SPEC-0001-custom-context-menu-commands.md
  - specs/SPEC-0005-retry-failed-operation.md
load_when:
  - "command line argument, start-up mode, second launch, single instance"
  - "status center, copy progress, undo, redo"
  - "retry, try again, failed file operation"
  - "HyperSearch, quick search, quick jump, command palette"
  - "DirectLook, preview viewer, space bar preview"
  - "check for updates, update channel, installer hooks"
  - "add-on, add-on store, theme store, install an add-on, HyperDownload"
  - "speed test, share link, outbound connection, proxy"
  - "converter window, helper process"
  - "custom command, custom action, toolbar button that runs a program, right-click menu command"
est_tokens: 1680
---

# app-features

## What this is

What `rustyfiles.exe` does, apart from drawing: start-up, file operations, search, preview,
conversion, updates, add-ons and every connection the app opens. The interface is
`subsystem.app-ui`, in the same crate.

## What you must know

**Entry.** `lib.rs:1143` `main` is one linear dispatcher over `argv[1]`. Helper and worker modes exit
before settings and logging; `installer::startup` (Velopack hooks, may exit) runs before the window
modes. A launch with a running copy is handed over a pipe (`rf_win::handover`). The flags
are contracts: `api/cli.md`.

**One exe, many roles.** The main window, dock/shell host, DirectLook, picker and the converter and
thumbnail helpers are all `rustyfiles.exe`. Decoders and converters run in helper processes so that a
crash ends the helper only. The process map is `architecture/process-topology.md`.

**Operation flow.** `ops.rs` decides (permanent or bin, ask or not) → `status_center.rs` opens a card
and a thread per operation → `rf_win::fileops`. `undo.rs` keeps the app's own undo list: 50 entries,
in memory, lost at exit. Which engine runs is `domain.file-management`; what may never be lost is
`crosscut.data-integrity`.

**Retry.** A failed copy, move, delete or extraction offers "Try again" for what is left (`keep_for_retry`,
`retry` in `status_center.rs`). What is left is worked out when the run ends, never at the click. A new
operation decides there whether it can be retried. Contract: SPEC-0005.

**Connections.** Every host the app contacts, with its trigger and default, is in the table of
`legal/user-data-transmission.md`; the formats are in `api/web-endpoints.md`. Shared proxy and
certificate handling is in `addons.rs` `agent_with`; use it for a new connection, add the host to that
table, and check that `PRIVACY.md` still holds. The add-on and theme lists are live files: see
`subsystem.build-release` before changing one.

**Add-ons.** `addons.rs` downloads a file, compares its SHA-256 with the list's entry and refuses a
difference (`:799`). What that check does and does not prove is in `crosscut.trust-boundaries`.

**Custom commands.** One list, `toolbar_commands` (`rf-settings` `quick_command.rs`), feeds the toolbar and,
where its `context` conditions fit, the right-click menu, ours or Windows' classic one (the default on
Windows, `ctx_menu/classic.rs`): file list, folder background, sidebar and Home's cards. Not archives,
servers, Home's recent items in Windows' menu or the replaced desktop. New fields may only be bool, text
or number: `parse_lenient` drops the whole list when one value does not parse, so an enum would cost an
older version every command. Contract: SPEC-0001. Starting one is `trust-boundaries.program-launch`.

**Isolation switches.** `RUSTYFILES_CONFIG_DIR` moves the settings and also turns off update checks,
registry re-pointing and the state API. `RUSTYFILES_MULTI_INSTANCE=1` turns off handover, the search
pipe and the DirectLook wake. Use both for every trial run.

## Sharp edges

All 2026-12-21, from static reading, not reproduced.

- Modes are tested at `argv[1]` only: a flag in another position is ignored or read as a path. A mode
  added above `installer::startup` skips the Velopack hooks.
- An update must be applied only on a start the user meant, never by a side process or an MSIX host
  (`installer.rs:30-57`).
- Positional booleans are easy to misread: `fileops::delete(&sent, false)` recycles.
- Tests in `bench.rs` run `tasklist` and `taskkill`; read a test before running it alone.

## Where the code is

- `crates/rf-app/src/lib.rs`: dispatcher, dialog registration, main services
- `crates/rf-app/src/{ops,status_center,undo,archive_view}.rs`, `organizer/`: operations
- `crates/rf-app/src/{quick_search,search_pipe,quick_jump,search_kinds}.rs`: search
- `crates/rf-app/src/look/`: DirectLook · `convert_*.rs`: converters
- `crates/rf-app/src/{installer,addons,themes_market,ferry,state_api}.rs`: updates, stores, network, scripts

## Leaves

- `api/cli.md`: load when a command-line flag or start mode is added, changed or called.
- `api/web-endpoints.md`: load when a catalogue file or a web request changes shape.
- `legal/user-data-transmission.md`: load when a connection is added or what it sends changes.
- `architecture/rustyfiles-web.md`: load when the speed-test link or the website contract is touched.
- `decisions/adr-0001-vendored-velopack.md`: load when Velopack is updated or patched.
- `specs/SPEC-0001-custom-context-menu-commands.md`: load when a custom command, its fields or its menu rows change.
- `specs/SPEC-0005-retry-failed-operation.md`: load when a card's "Try again" or what it repeats changes.
- `decisions/adr-0002-ring-not-aws-lc.md`: load when ureq, rustls, russh or quinn is updated.

## Neighbours

- `subsystem.windows-integration`: the Win32 side of every operation.
- `subsystem.process-boundaries`: picker pipe, elevated helper, guard exit codes.
- `subsystem.archives`, `subsystem.ferry`, `subsystem.settings`, `subsystem.core-data`: the engines behind
  the actions.
- `crosscut.trust-boundaries`: updates, add-ons, pipes; cross before changing any of them.
