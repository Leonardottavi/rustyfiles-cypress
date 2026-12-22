---
source-title: Shell replacement, default handlers, registry class merge, keyboard hooks
source-url: https://learn.microsoft.com/en-us/windows/configuration/shell-launcher/
source-maintainer: Microsoft Learn
source-version-coverage: "Windows 10 and later where stated; the Default Programs page excludes Windows 10"
retrieved: 2026-12-21
license: see source
raw: withheld — retrieved through a summarising web fetch, so no page file was held; the brief forbids downloading
reliability: official
---

# Replacing parts of the Shell

Other sources used (under https://learn.microsoft.com/en-us/windows/win32/):
- shell/default-programs
- sysinfo/merged-view-of-hkey-classes-root
- winmsg/lowlevelkeyboardproc

## Replacing Explorer as the shell

- The documented feature is Shell Launcher: Enterprise/LTSC, Education, IoT Enterprise/LTSC
  only (not Pro, not Home). v2 (Windows 10 1809+) also hosts UWP shells.
- The custom shell runs with the signed-in user's rights. A shell that must be elevated needs
  UAC off under Shell Launcher.
- Do not use a shell executable that starts another process and exits; Launcher watches the
  first process and acts on its exit code.
- Setting a custom shell before OOBE is unsupported.
- No current official page on writing the Winlogon `Shell` value by hand (per user or machine)
  was retrieved. A web search turned up only legacy and community material: unverified.
- A legacy embedded-Windows page (seen only in search results, not fetched) warns that a shell
  that cannot start registry tools may leave recovery only by offline registry editing.

## Default handlers

- The user owns defaults: an application should never reclaim one without asking.
- Per-user class registrations override machine ones; a post-install machine-level claim can
  silently lose to an existing per-user default.
- Register application-specific ProgIDs; do not overwrite an extension's generic key.
- Prefer the system association UI over a home-made one.
- The Default Programs page states it does not apply to Windows 10 (the mechanism changed) and
  its API set is deprecated from Windows 8. No current page on UserChoice or on replacing the
  folder `open` verb (default file manager) was retrieved.

## HKCU / HKLM class merge

- HKCR merges `HKCU\Software\Classes` over `HKLM\Software\Classes`; a per-user subkey hides the
  machine one. For a listed set (CLSID, `*\shellex`, Folder, Drive and others) merging is at
  the next subkey level.
- Elevated processes do not honour per-user COM classes (see the elevation source).
- Consequence for undo: removing a per-user override restores the machine value only if the
  per-user key was not there before; record the previous state rather than assume absence.
  (Inference from the merge rules.)

## Low-level keyboard hook (WH_KEYBOARD_LL)

- Runs on the installing thread, which needs a message loop.
- Must return within `LowLevelHooksTimeout`; Windows 10 1709+ caps it at 1000 ms. On Windows 7
  and later a hook that times out is silently removed and the program cannot detect it.
- Hand work to another thread and return at once; on the same dedicated-thread advice, prefer
  Raw Input when only monitoring.
- Call CallNextHookEx when not consuming the event; negative nCode must be passed through.
- The callback runs before the asynchronous key state updates.

## Project observations (from source, not upstream)

- `crates/rf-shellguard` installs `WH_KEYBOARD_LL` (`src/win/hotkey.rs`): the silent-removal
  rule applies to it.
- `crates/rf-win/src/default_fm.rs` writes an empty `DelegateExecute` value to beat HKLM's; the
  semantics of that value were not covered by any page read.
