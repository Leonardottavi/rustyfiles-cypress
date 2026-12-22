---
id: domain.shell-integration
tier: 2
kind: domain
title: shell-integration — the levels at which rustyfiles takes over from Explorer, and the way back from each
repo: crates/rf-shellguard
owns:
  - shell-integration.menu
  - shell-integration.vocabulary
  - shell-integration.levels
  - shell-integration.way-back
requires:
  - subsystem.process-boundaries
peers:
  - subsystem.windows-integration
  - subsystem.app-features
  - subsystem.app-ui
  - expertise.windows-platform
artifacts:
  - best-practices/shell-integration.md
  - decisions/adr-0007-dialog-dll-per-user-copy.md
load_when:
  - "replace Explorer, shell mode, Winlogon Shell"
  - "default file manager, folder verb, open folders in rustyfiles"
  - "Open/Save dialogs in other programs, app keeps Windows' dialog"
  - "hide the taskbar, dock beside Explorer, desktop cover"
  - "bring Explorer back, escape chord, no desktop"
  - "uninstall undo, registry left behind, Store edition"
  - "Win+E, Alt+Tab, Windows key"
est_tokens: 1550
---

# shell-integration

## What this is

rustyfiles can take over parts of what Explorer does. Each part is a separate switch, is written for
the current user only, and has its own way back.

## What you must know

**Words.** *Beside*: the dock runs while Explorer is still the shell. *Shell mode*: Windows starts the
guard instead of Explorer at sign-in. *Host*: the `rustyfiles.exe --shell` (or `--dock`) process.
*Guard*: `rustyfiles-shellguard.exe`. *Cover*: our desktop drawn over Explorer's. *Picker*: our window
standing in for an Open/Save dialog.

**The levels.**

| Level | What changes in Windows | Written by | Way back |
|---|---|---|---|
| Default file manager | `HKCU\Software\Classes`: `Folder\shell\open` and `explore`, Win+E, bin and This PC verbs | `rf-win/src/default_fm.rs` | the switch; `default_fm_undo.rs` |
| Open/Save dialogs | `HKCU` COM class of both dialog classes | `rf-win/src/dialog_reg.rs` | the switch; a registration whose DLL is gone is removed at start |
| Start at sign-in | a scheduled task with least privilege | `rf-win/src/dialogs.rs:143` | the switch |
| Dock beside Explorer | work area; Explorer's taskbar hidden, only with the guard confirmed running | host, `rf-win/src/taskbar_hide.rs` | host exit; the guard restores it if the host dies |
| Desktop cover | nothing of Explorer's | `rf-win/src/desktop/cover.rs` | windows close with the host |
| Shell mode (experimental) | `HKCU\...\Winlogon\Shell` names the guard | `rf-win/src/shell_switch.rs` | below |
| Administrator jobs | a task and a Program Files copy | `rf-elevate` | the switch (asks for rights once) |

**Ways back from shell mode.**
- Turn the switch off: Explorer returns at the next sign-in.
- Hold Shift at sign-in, or start in Safe Mode: Explorer this once, the value stays.
- Ctrl+Alt+Shift+E with the left Alt, or `rustyfiles-shellguard.exe --panic`: Explorer now.
- A crash loop or a failed self-test does the same by itself. Every way back except Safe Mode and Shift
  also turns the switch off (`machine.rs` `deletes_value`).
- After a fall-back the app says once why Explorer is the shell. Turning shell mode on again clears the
  recorded reason and the crash list, or the guard would end it by the old record (SPEC-0003,
  `shell_switch.rs`).
- By hand: `reg delete "HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon" /v Shell /f`
  (from `rf-shellguard/src/messages.rs`; not executed here).

**Rules that bind every level.**
- Per user, no administrator rights. So programs running as administrator, and 32-bit programs, keep
  Windows' own dialog (`dialog_reg.rs:1-4`).
- Off until the user says yes, and turning a switch off undoes it. A new install asks once, at its first start,
  whether folders open in rustyfiles, with the Open/Save dialogs as a tick that is normally set. It does not ask
  in a portable copy, in the Store edition, or when another file manager already opens folders
  (`rf-app/src/installer.rs:97-102`, `:783-861`).
- Undo removes only what names us: a shell or verb the user set another way is left alone
  (`shell_switch.rs` `set`, `rf-launcher/src/open.rs` `ours`).
- A registration must never point at a missing file (issue 82: other programs' dialogs failed).
- A Store uninstall runs none of our code, so `rustyfiles-open.exe` stays outside the package and
  undoes the rest at the next start.
- Never make any of these changes in a test or on the user's own session (`AGENTS.md`).

## Sharp edges

All 2026-12-21, from static reading, not reproduced.

- Undo gives another program's `Directory` and `Drive` handlers back only if that program still exists
  (issue 4454). The `Folder` verbs and the Win+E class are removed, not restored
  (`default_fm_undo.rs` `disable`).
- AltGr is reported as Ctrl + right Alt. The chord counts only the left Alt, or typing would delete
  the `Shell` value (`rf-shellguard/src/win/hotkey.rs`).
- Explorer cannot take the desktop back while `ShellAppRuntime.exe` holds the shell window; the guard
  ends it first (`win/procs.rs`, issue 812).
- In the Store edition, `HKCU` writes are virtualized unless the manifest exempts them
  (`rf-win/src/package.rs`).
- Which shell-mode parts ran on a real Windows without Explorer is not recorded; several headers say
  "NOT RUN".

## Where the code is

- `crates/rf-win/src/{default_fm,default_fm_undo,dialog_reg,shell_switch,taskbar_hide}.rs`,
  `shellhost/`, `trayhost/`, `winkey/`, `switcher/`, `desktop/`
- `crates/rf-app/src/shell/`, `crates/rf-app/src/dock/`, `crates/rf-shellguard/src/`
- Project notes, to check against source: `docs/design/{shell-host,shell-gaps,shell-keys,taskbar-hide,tray-host,desktop}.md`

## Leaves

- `best-practices/shell-integration.md`: load when a level is added or changed, to compare it with
  what Microsoft documents.
- `decisions/adr-0007-dialog-dll-per-user-copy.md`: load when the dialog registration or the place of
  the DLL changes.

## Neighbours

- `subsystem.process-boundaries`: the guard, the DLL and the helper (loaded with this node).
- `subsystem.windows-integration`: threads, hooks, tray and desktop code.
- `subsystem.app-features`: when a switch takes effect. `subsystem.app-ui`: its settings row.
- `expertise.windows-platform`: COM, pipe and elevation rules.
