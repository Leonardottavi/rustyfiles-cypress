# Local pipes, events and helper protocols

Read from source on 2026-12-21, not exercised. The security reasoning belongs to
`crosscut.trust-boundaries`; the programs to `subsystem.process-boundaries` and
`subsystem.windows-integration`. Paths are under `crates/`.

| Channel | Ends | Shape | Source |
|---|---|---|---|
| instance pipe `\\.\pipe\{app}-{user}{suffix}{session}` | second start → running app | one message, at most 64 KiB; replies `q`, `ok`, `leaving`, `failed` | served by `rf-win/src/handover.rs:403`, protocol `:14-25`; name `single_instance.rs:41` |
| search pipe `<instance>-search` | Dock → app; the reply returns on the Dock's control pipe | tab-separated line, `\x01qs-files` and `\x01qs-files-reply` | `rf-app/src/search_pipe.rs:1-20` |
| state pipe `rustyfiles-state-{user}-{session}` | app → user's scripts | JSON `{"version":1,"windows":[...]}`; off by default | `rf-win/src/statepipe.rs:31`, `rf-app/src/state_api.rs` |
| DirectLook pipe | app → preview process | one message per line | `rf-app/src/look/ipc.rs` |
| pick pipe | dialog DLL in another app ↔ `--pick` process | below | `rf-dialog/src/ipc.rs` |
| elevated helper pipe | app ↔ administrator helper | below | `rf-elevate/src/lib.rs` |
| shell guard events | guard ↔ shell host | below | `rf-shellguard/src` |
| thumbnail helper | app ↔ `--thumb-helper` | stdin/stdout, below | `rf-app/src/video_thumb.rs` |

## Pick pipe

- `\\.\pipe\rustyfiles-pick-<pid>-<n>-<128-bit hex>`. The DLL is the server:
  first instance only, one client, remote clients refused, 15 s to connect
  (`ipc.rs:221-261`).
- Frame: u32 little-endian length, then JSON; at most 16 MiB
  (`proto.rs:109-126`). `Request` and `Response` are at `proto.rs:25,70`.
- The DLL accepts only a client whose image is the expected `rustyfiles.exe` or
  is in the Store package (`ipc.rs:167-179,273`). The app accepts only a pipe
  name of this shape (`rf-app/src/picker.rs:108`).
- **Compatibility:** an app may still hold an older DLL while the program is
  newer, so an added field needs `#[serde(default)]` (`proto.rs:47-77`).

## Elevated helper pipe

- `\\.\pipe\rustyfiles-elevated-<sid>`; SYSTEM and that user only, remote
  clients refused (`lib.rs:64,147`, `win.rs:916`).
- One request line per connection, at most 64 KiB: `version`, `mft <A-Z>`,
  `shortcut`, `deleteshared`, `usbstop <A-Z>`, `usbresume <id>`. Anything else
  is `refused` (`Request::parse`, `lib.rs:270`).
- Answers are one line; `mft` answers with the binary stream `RFMT` version 1
  (`wire.rs`).
- `HELPER_VERSION` (`lib.rs:39`, 9 on 2026-12-22) rises only when the helper changes; the app
  compares it (`rf-app/src/admin_helper.rs:48`).
- Exit codes: 0 done, 2 bad arguments, 3 not elevated, 4 failed.
- Static reading, not reproduced: the helper confirms a shortcut edit only when
  target, arguments or working directory change (`win.rs:543-556`).

## Shell guard

- The host reports ready on `Local\rustyfiles-shell-ready-<guard pid>`, passed
  in `RUSTYFILES_SHELL_READY_EVENT`, within 30 s (`machine.rs:25`).
- Host exit codes: 78 leave for Explorer, 77 restart, 0 clean and restarted
  (`machine.rs:39-44`).
- `Local\rustyfiles-shellguard-escape` asks the guard to give Explorer back
  (`win/session.rs:24-37`).
- Both share `shell-state.json` (`data/local-state-files.md`).

## Thumbnail helper

Little endian. Request `RFT1`, size u32, count u32, the path as u16 units. Reply
`RFA1`, status u8, and on success width u32, height u32, BGRA pixels
(`video_thumb.rs:59-64`).

## With other programs

- HyperDownload: aria2-style JSON-RPC on `127.0.0.1`, port and secret from the
  add-on's `rpc.json` (`rf-app/src/hyperdownload.rs:244`); browser host
  `com.gelenmedya.hyperdownload`.
- QuickLook pipe `QuickLook.App.Pipe.<SID>`; Seer and Everything by
  `WM_COPYDATA` (`rf-app/src/quicklook.rs`, `seer.rs`, `rf-win/src/everything.rs`).
- macOS and Linux use Unix sockets with mode 0600 for state and hand-over
  (`macos/Sources/RustyFiles/StateAPI.swift:89`, `rf-linux/src/platform.rs:3560`).
