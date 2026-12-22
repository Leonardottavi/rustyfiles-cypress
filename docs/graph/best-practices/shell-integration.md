# Shell integration: the standard and this project's stance

Read statically on 2026-12-21; nothing was run. "Measured" means read in source. General COM, DLL, pipe
and elevation rules are in [windows-platform.md](windows-platform.md).

## The standard

From Microsoft's pages on [file operations, dialogs and verbs](../sources/normalized/shell-integration-operations.md)
and on [replacing parts of the shell](../sources/normalized/shell-integration-replacement.md).

1. `IFileOperation` runs on an STA thread only.
2. After `PerformOperations`, always ask `GetAnyOperationsAborted`: success is returned after a cancel too.
3. Setting flags replaces the defaults. `FOF_NOCONFIRMATION` answers yes to every question.
4. A stand-in for the file dialog must answer every interface its hosts ask for. Replacing the dialog is
   covered by no page read: unsupported territory.
5. Prefer static verbs in the registry to code loaded into other programs.
6. The user owns the defaults: never take one back without asking.
7. A per-user class hides the machine's. Record what was there before writing, so undo can restore it
   (inference from the merge rules).
8. The documented way to replace Explorer is Shell Launcher, on Enterprise, Education and IoT editions.
   No official page on writing the per-user `Shell` value was found.
9. A low-level keyboard hook returns within its time limit (at most 1000 ms) or Windows removes it
   without notice. It passes on what it does not use.

## Where this project stands

| # | Stance | Evidence |
|---|---|---|
| 1 | Measured: shell calls go through pumped STA threads | `crates/rf-win/src/sta.rs`, `fileops.rs` |
| 2 | Measured at both places that run the engine | `fileops.rs:880`, `recycle.rs:392` |
| 3 | Measured: undo and recycle flags are set explicitly. Recycling uses `FOF_NOCONFIRMATION`, so the app asks its own questions first | `fileops.rs:157,276`, `recycle_asking` |
| 4 | Partly: the DLL wraps the real dialog and falls back to it; programs known to break are on a list. Interfaces were not compared one by one | `crates/rf-dialog/src/lib.rs` |
| 5 | Meets for folders: static verbs. The dialog needs a DLL by its nature | `default_fm.rs` |
| 6 | Mostly: off until the user agrees, in Settings or in the question at the first start (`domain.shell-integration`), a switch for each, archives are only offered. While its switch is on, the program points its own registrations at the current build | `default_fm.rs` `register_app`, `dialog_reg.rs` `point_to`, `heal` |
| 7 | Partly: another program's `Directory` and `Drive` handlers are saved and given back if it still exists. `Folder` verbs and the Win+E class are removed, not restored. `enable` writes the dialog classes without saving a per-user value that was there | `default_fm_undo.rs` `give_back_folders`, `disable`; `dialog_reg.rs` `disable` |
| 8 | Departs, see below | `shell_switch.rs`, `crates/rf-shellguard` |
| 9 | Measured in part: the key layer's callback may not lock, allocate or log, and a watchdog installs a lost hook again; the guard's hook passes events on | `winkey/layer.rs:4-7`, `winkey/service.rs:95-130`, `rf-shellguard/src/win/hotkey.rs:75` |

## Departures

- **Shell mode writes `HKCU\...\Winlogon\Shell` by hand** instead of using Shell Launcher. The reason is
  not recorded; Shell Launcher does not exist on Home and Pro. The answer in the code is the guard: it is
  the shell, starts the host and brings Explorer back ([ADR-0006](../decisions/adr-0006-shell-guard-program.md)).
- **The Open/Save dialog is replaced for other programs** through a per-user COM registration
  ([ADR-0007](../decisions/adr-0007-dialog-dll-per-user-copy.md)).

Neither is recorded as an owner-approved deviation.

## What was not measured

- Whether the guard's own hook is installed again after Windows removes it.
- Behaviour on managed PCs, with Shell Launcher present, or with several users signed in.
- What an empty `DelegateExecute` value does, which the folder verbs rely on; no source read covers it.
