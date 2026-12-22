# Windows as this project uses it

Owners: `subsystem.windows-integration` and `expertise.windows-platform`. Read from source on
2026-12-21; nothing was run. The platform's rules and the stance on them are in
[`../best-practices/windows-platform.md`](../best-practices/windows-platform.md).

## Versions and architectures

| Topic | In the tree | Source |
|---|---|---|
| Supported | Windows 11 x64 and ARM64; "also runs on Windows 10, where it is tested less" | `README.md:483` |
| Lowest build | not recorded | |
| Windows 11 test | build 22000 | `crates/rf-win/src/osver.rs` `WIN11_BUILD` |
| Mica and Acrylic | build 22621; an unreadable build counts as yes | `osver.rs` `SYSTEM_BACKDROP_BUILD` |
| ARM64 | own release build and update channel; no x86-only code without a `cfg` | `.github/workflows/release.yml`, `AGENTS.md` |
| 32-bit | not built, so 32-bit programs keep Windows' file dialog | `crates/rf-win/src/dialog_reg.rs:1-4` |
| x64 only | the floating-point guard | `crates/rf-win/src/fp_guard.rs` |
| C runtime | linked into every binary | [ADR-0003](../decisions/adr-0003-static-c-runtime.md) |

## What the program writes into Windows

Everything is for the current user unless the row says administrator.

| Where | For | Code |
|---|---|---|
| `HKCU\Software\Classes\Folder\shell\open`, `explore`; Win+E class; This PC and bin verbs | default file manager | `rf-win/src/default_fm.rs`, `default_fm_undo.rs` |
| `HKCU\Software\Classes\rustyfiles.Archive`, `OpenWithProgids`, `RegisteredApplications` | offered for archives; changes no default | `default_fm.rs` `register_app` |
| `HKCU\Software\Classes\CLSID\{two dialog classes}\InprocServer32` | Open/Save dialogs | `dialog_reg.rs` |
| `HKCU\...\Winlogon\Shell` | shell mode | `shell_switch.rs`; deleted by the guard, `rf-shellguard/src/win/registry.rs` |
| `HKCU\...\CurrentVersion\Run`: `rustyfiles`, `DirectLook`, `rustyfiles uninstall check` | start at sign-in, clean-up after a Store uninstall | `rf-win/src`, `rf-launcher/src/open.rs` |
| Task `rustyfiles start (<user>)` | start at sign-in, least privilege | `dialogs.rs:143` |
| Task `rustyfiles helper <sid>` and `%ProgramFiles%\rustyfiles-helper\` | elevated helper; administrator | `rf-elevate/src/win.rs` |
| `HKCU\...\NativeMessagingHosts\com.gelenmedya.hyperdownload` | the HyperDownload browser add-on | `rf-app/src/hyperdownload.rs` |
| `...\SessionInfo\<n>\RunStuffHasBeenRun` | says sign-in programs ran, in shell mode | `rf-win/src/startup/` |
| Work area, taskbar visibility, session colours (not registry) | dock and shell mode | `rf-win/src/taskbar_hide.rs`, `shellhost/` |

`RUSTYFILES_CONFIG_DIR` keeps a trial copy from re-pointing the first three. It does not undo what is
there. In the Store package, `HKCU` writes are virtualized unless the manifest exempts them
(`rf-win/src/package.rs:1-3`).

## What it needs from Windows

- **A shell window**, for `IFileOperation`: without one the engine is refused, not awaited
  (`engine_guard.rs`).
- **Pumped STA threads**, for every shell call (`sta.rs`).
- **DirectComposition and Windows.Graphics.Capture** for glass, with Desktop Duplication as the
  fallback (`crates/rf-glass`).
- **Windows Search**, optional; the own name index and a walk cover for it.

## Not recorded

The full list of registry values read; behaviour under roaming profiles, managed policies and High
Contrast; which Windows builds each release was tried on.
