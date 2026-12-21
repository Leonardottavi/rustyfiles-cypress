# Objectives

What the project is for, inferred from source and the README on 2026-12-21. The
owner has not confirmed the wording. Owner node: `root`.

## replace-explorer

Let a user do in rustyfiles everything they do in File Explorer, and step by
step, by choice, let it take Explorer's place in Windows.

**Grounded in** `domain.file-management` (what a file manager must get right)
and `domain.shell-integration` (what Windows expects of a program in Explorer's
place), with their pages in `best-practices/`.

**The steps, each a switch the user turns on and can turn back:**

| Step | What changes | Evidence |
|---|---|---|
| beside Explorer | nothing in Windows; the default | `README.md`, "Experimental on Windows" |
| default file manager | folders and Win+E open in rustyfiles, for this user | `crates/rf-win/src/default_fm.rs:26` |
| Open/Save dialogs | other apps' dialogs show the rustyfiles picker | `crates/rf-win/src/dialog_reg.rs:25` |
| Dock and desktop | the taskbar is hidden behind a guard | `crates/rf-shellguard/src/beside.rs:150` |
| Windows shell | rustyfiles starts at sign-in instead of Explorer | `crates/rf-win/src/shell_switch.rs:58` |

**State.** The README calls the Dock, the desktop and the shell experimental and
off by default, tried on one PC with two monitors.

**What must hold at every step** (visible in source, not run here):

- The user can always get Explorer back: Safe Mode, Shift at sign-in, an escape
  key, and a guard that gives up after repeated crashes
  (`crates/rf-shellguard/src/machine.rs`).
- If the picker cannot answer, the app gets Windows' own dialog
  (`crates/rf-dialog/src/lib.rs:472-488`).
- The Store edition's uninstall undoes only registrations that name rustyfiles
  (`crates/rf-launcher/src/open.rs:146`).

**Measure of success:** not recorded. **Known gaps:** the project keeps its own
list in `docs/design/shell-gaps.md`, not checked here.
