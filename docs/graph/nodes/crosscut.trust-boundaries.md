---
id: crosscut.trust-boundaries
tier: 2
kind: crosscut
title: trust-boundaries — where untrusted programs, files, peers and downloads meet rustyfiles, and what holds each line
repo: crates/rf-elevate
trust: true
owns:
  - trust-boundaries.menu
  - trust-boundaries.boundary-map
  - trust-boundaries.elevation-rules
  - trust-boundaries.program-launch
  - trust-boundaries.known-gaps
requires:
peers:
  - crosscut.data-integrity
  - subsystem.process-boundaries
  - subsystem.app-features
  - subsystem.archives
  - subsystem.ferry
  - subsystem.build-release
  - expertise.github-actions
  - method.security-controls
artifacts:
  - architecture/signpath.md
  - legal/index.md
  - legal/user-data-transmission.md
  - specs/SPEC-0001-custom-context-menu-commands.md
load_when:
  - "security review, threat model, trust boundary"
  - "privacy policy, privacy page, telemetry, PRIVACY.md, outbound request, user data sent"
  - "administrator rights, elevation, UAC, named pipe security"
  - "is this download verified, SHA-256, bad checksum, signature, code signing"
  - "pairing, trusted device, host key, peer certificate"
  - "DLL loading, injection, untrusted file, untrusted archive"
  - "crates/rf-elevate/**, crates/rf-dialog/**, crates/rf-shellguard/**, crates/rf-launcher/**, crates/rf-nearby/**"
  - "crates/rf-app/src/picker.rs, crates/rf-app/src/admin_helper.rs, crates/rf-app/src/installer.rs, crates/rf-app/src/addons.rs"
  - "crates/rf-app/src/themes_market.rs, crates/rf-app/src/theme_bundle.rs, crates/rf-app/src/ferry.rs, crates/rf-app/src/state_api.rs"
  - "crates/rf-app/src/hyperdownload.rs, crates/rf-app/src/search_pipe.rs, crates/rf-app/src/look/ipc.rs, crates/rf-app/src/dock/cal_feed.rs"
  - "crates/rf-win/src/single_instance.rs, crates/rf-win/src/handover.rs, crates/rf-win/src/statepipe.rs, crates/rf-win/src/extpin.rs"
  - "crates/rf-win/src/dialog_reg.rs, crates/rf-win/src/default_fm*.rs, crates/rf-win/src/shell_switch.rs, crates/rf-win/src/mft.rs"
  - "crates/rf-win/src/sftp.rs, crates/rf-win/src/ftp.rs, crates/rf-win/src/desktop/shared_delete.rs, crates/rf-mac/src/updates.rs"
  - "vendor/velopack/**, .github/workflows/**, .signpath/**, scripts/vpk-sign.ps1"
  - "start a program with file names, drop files on a program, custom command, command injection, cmd quoting"
  - "crates/rf-app/src/program_launch.rs, crates/rf-app/src/quick_commands.rs, crates/rf-settings/src/quick_command.rs"
  - "**/addons.json, **/themes.json, **/deny.toml"
est_tokens: 2580
---

# trust-boundaries

## What this is

The lines where something rustyfiles does not control reaches code that acts for the user, and the
check at each line. A change under the paths in `load_when` takes the security pass.

## What you must know

| Boundary | Untrusted side | What holds it | Code |
|---|---|---|---|
| Elevated helper pipe | every program of the same user | DACL (SYSTEM + that user), first instance, no remote clients, strict request parser, own confirmation box | `crates/rf-elevate/src/{lib,win}.rs` |
| Helper binary | programs that can write the app folder | the task runs only the Program Files copy; the client accepts only that image | `lib.rs:1-15`, `win.rs` `server_image` |
| Dialog pick pipe | other programs of the user | random name, first instance, no remote clients, client image must be our exe | `crates/rf-dialog/src/ipc.rs:219-279` |
| Dialog DLL in host apps | the host and other injected code | wraps the real dialog; lists of programs it leaves alone | `crates/rf-dialog/src/lib.rs` |
| Launch (hand-over) pipe | other accounts and programs | no remote clients, 64 KiB messages; the sender checks that the server is this account; default DACL, first instance not claimed | `crates/rf-win/src/handover.rs:403-420`, `:509` |
| Dock, DirectLook and search pipes | other accounts and programs | first instance, no remote clients, 64 KiB messages; the same check by the sender; default DACL | `crates/rf-win/src/single_instance.rs:209`, `:432` |
| State pipe | other users | off by default; DACL user + SYSTEM + Administrators | `crates/rf-win/src/statepipe.rs:35` |
| Winlogon `Shell` value | a broken or hostile shell host | guard with Safe Mode, Shift, chord and crash-loop exits | `crates/rf-shellguard/src/machine.rs` |
| App update | the network | TLS with the Windows certificate store; Velopack checksums | `vendor/velopack/src/`, `installer.rs` |
| Add-ons and themes | the network, the list's author | SHA-256 from the list; themes are whitelisted data files | `addons.rs:779`, `themes_market.rs:81`, `theme_bundle.rs` |
| Ferry peers | devices on the local network | off by default; TLS with self-signed certificates, trust by fingerprint, two-sided six-digit pairing | `crates/rf-nearby/src/{tls,trust,transfer}.rs` |
| SFTP servers | the network | `known_hosts`: unknown key asks, changed key is refused | `crates/rf-win/src/sftp.rs:178-221` |
| Archives and previews | whoever made the file | name checks, link checks, size limit on automatic extraction | `crates/rf-archive/src/lib.rs` |
| Context-menu handlers | third-party DLLs | no isolation: they run in-process; after a crash inside one they are left out (`windows-integration.menu-guard`) | `crates/rf-win/src/ctxmenu.rs`, `extpin.rs`, `menu_guard.rs` |
| Programs started with file names (custom commands, files dropped on a program or shortcut) | whoever named the file or folder | the launch guard, below | `crates/rf-app/src/program_launch.rs` |

**Elevation rules**, as `rf-elevate` states them. A new helper job keeps all of them.
1. The caller is hostile. Any program of the user can open the pipe, so the check is in the helper.
2. A job is a named, narrow request parsed exactly (`Request::parse`), never a command line or a free path.
3. A destructive or privilege-changing job is confirmed in the helper's own window, default No. A
   lower-integrity program cannot press its buttons.
4. The helper never turns "run as administrator" on for a shortcut.
5. It returns only names the caller could list itself (`listable_folders`).

**Launch guard.** A file or folder name must never run as a command. The exact rules and the attacks tried
are SPEC-0001, D4 to D7; the code is `program_launch.rs`.
1. Custom commands and file drops start through `launch` or `start` and say their `Rights`. Dropped files
   are `AsUser`, never elevated. A new feature that hands file names to a program uses the same way.
2. `refusal` runs before anything starts and before any administrator prompt. It refuses characters cmd or
   a Unix shell acts on, a path for PowerShell with no `-File` before it, a path cmd would split when
   another program starts that cmd, and `{folder}` inside a longer argument that a shell reads.
3. `check_start_folder`: cmd also puts the name of the folder it starts in into the line (`%CD%`, `%__CD__%`, `!CD!`), so
   that name is held to the same rule.
4. cmd does not start in a network folder but in `C:\Windows`, without an error. A command cmd reads is refused when its
   folder begins with two slashes. Files dropped on a program are exempt: there is no working folder to choose.
5. An elevated batch file runs through the system folder's own `cmd.exe` with a line built here, never
   through `ComSpec`. An elevated start does not use the open folder unless the command names it.

It cannot see everything, because it knows shells by name only. Paths reach these unchecked: a shell under
another file name, a shell behind a variable of the user's, a script or unlisted program that hands its
arguments to a shell. The start folder is checked for cmd only: `$PWD` without quotes in a `bash -c` text is not.
A `%NAME%` whose value holds a lone quote also escapes the quote check.

**Same user is not a boundary for the app itself.** `SECURITY.md` puts attackers who already run code
as the user out of scope, while the helper treats those same programs as the threat. Both hold: the
helper adds rights that such a program does not have.

## Sharp edges

2026-12-21 unless dated, from static reading, not reproduced. Severity not assessed.

- 2026-12-22: SPEC-0001's security signature is open; the network-folder rule (4) has had no security re-check (plan §12, row 74).
- The helper confirms a shared shortcut only when target, arguments or working directory change.
  Comment, icon, hotkey and window state change without a question (`win.rs:543-556`).
- `rf-dialog/src/lib.rs:67` loads `comdlg32.dll` by bare name. Whether that is acceptable is open.
- An add-on's SHA-256 comes from the same list as its URL, with no signature; `http://` URLs are
  accepted; `RUSTYFILES_ADDONS_MANIFEST` can name another list in release builds (`addons.rs:542`).
- The hand-over and state pipes do not claim the first instance; three pipes use the default descriptor.
  The comparison is in `best-practices/windows-platform.md`; the impact is not assessed.
- No package signature check was seen in the Velopack client.
- The mDNS library in use has daemon panics reachable from the local network, fixed only in later
  major lines; see `libraries/mdns-sd.md`.
- An archive password given to `Rar.exe` is visible in the process list (`rf-archive/src/winrar.rs:126`).
- A release can go out untested or unsigned without an error: `subsystem.build-release`, "Sharp edges".
- FTP sends credentials in clear text; no FTPS flag was seen (`ftp.rs:128`).

## Leaves

- `specs/SPEC-0001-custom-context-menu-commands.md`: load when a launch rule, a placeholder or an elevated start changes.
- `architecture/signpath.md`: load when signing, `.signpath/` or the signing steps change.
- `legal/user-data-transmission.md`: load when a change sends something about the user off the PC.
- `legal/index.md`: load when a question turns on a law, a licence or outside terms.

## Neighbours

- `crosscut.data-integrity`: archive containment and file-operation invariants.
- `subsystem.process-boundaries`: roles and compatibility rules of the separate programs.
- `subsystem.app-features`: updates, add-ons and every connection.
- `subsystem.archives`, `subsystem.ferry`: the engines that read what others made or sent.
- `subsystem.build-release`: workflows, tokens, dependency gate; with `expertise.github-actions` when a
  workflow changes.
- `method.security-controls`: the general controls behind a new boundary.
