# Library: windows-rs

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| windows 0.62 | 0.62.2 | root workspace; also in `crates/rf-mac/Cargo.lock` | features in root `Cargo.toml`; `rf-elevate`, `rf-launcher` and `rf-shellguard` keep their own lists |
| windows-core 0.62 | 0.62.2 (`windows-implement` 0.60.2, `windows-interface` 0.59.3) | `rf-dialog`, `rf-glass`, `rf-win`, `rustdecoder` | COM traits and macros |
| windows-registry 0.6 | 0.6.1 | `rf-app`, `rf-launcher`, `rf-win` | |
| windows-collections 0.3 | 0.3.2 | `rf-glass`, `rf-win` | `IIterable` |

- **Name:** windows-rs
- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/microsoft/windows-rs
- **Lockfile / manifest line:** `Cargo.toml:70` (features), `Cargo.toml:189`, `Cargo.lock:10930`
- **License:** MIT OR Apache-2.0
- **Maintenance signal:** docs.rs listed 0.101.0 (2026-11-30) as newest on 2026-12-21
- **Last reviewed:** 2026-12-21 by docs-librarian

The lock also holds `windows-sys` in several majors, pulled by other crates.

## 1. Role in this project

Every Win32, COM and WinRT call of the program, in the app and in the four small binaries around it.

## 2. Install

A Cargo dependency. A new API usually needs its module's feature added to the manifest that builds the
crate: the workspace list, or the crate's own list where it keeps one.

## 3. Used API surface

Largest modules: `UI::WindowsAndMessaging`, `UI::Shell`, `System::Com`, `System::Threading`,
`Storage::FileSystem`, `Graphics::Gdi`, `Graphics::Direct3D11`, `System::Pipes`, and WinRT for OCR, PDF,
capture and the Store.

COM objects written here with `#[implement]`: the file dialog stand-in, its event relay and class
factory (`crates/rf-dialog/src/lib.rs`), the file-operation sink (`rf-win/src/fileops.rs:779`), the
context-menu site (`ctxmenu.rs:191`), UI Automation providers (`picker_uia.rs`), a shell window
(`shell_window.rs:40`), a data object (`vfiles.rs:810`) and audio callbacks (`sysstatus/audio.rs`).

## 4. Project idioms

- Ownership: `as_raw` leaves the pointer with the wrapper; `into_raw` gives it up and the caller must
  release it; `from_raw` takes ownership; `from_raw_borrowed` only borrows; `cast` is `QueryInterface`.
- Say `Agile = false` for an object with apartment-bound state. The macro's default is agile. The
  dialog and the context-menu site do; the other objects above rely on the default, and whether that is
  right for each was not audited.
- Copy state out of a `RefCell` before any Shell or COM call (`Dialog::picked`,
  `crates/rf-dialog/src/lib.rs`, issue 1126).
- Shell calls go to a shell thread through `rf-win/src/sta.rs`.

## 5. Pitfalls and sharp edges

- 2026-12-21, patched vtables: `rf-dialog/src/lib.rs:242-303` copies and patches the vtables of
  windows-rs objects, with lengths taken from `windows-core` types. An upgrade can break it silently.
- 2026-12-21, uncounted pointers: the dialog's `Relay` holds the wrapper's address without a
  reference; `Drop` must unadvise it first.
- 2026-12-21, panics at the ABI: unwinding out of an `extern "system"` function is undefined
  behaviour, and this workspace's release build aborts instead ([rust.md](rust.md)).

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** RustSec
- **Known CVEs affecting this pin:** none found on 2026-12-21 (a web search, not `cargo audit`);
  RUSTSEC-2022-0008 was fixed in 0.32.0
- **Watcher:** `cargo-deny` on pull requests

## 8. Upgrade path

- **Previous pin we ran:** not recorded
- **Next pin we are watching:** 0.101.0. COM implementations must then be `'static + Send + Sync`,
  which the dialog's `RefCell` state is not; `VARIANT` and `PROPVARIANT` no longer clear themselves on
  drop; `Weak` loses `Send` and `Sync`. Samples do not transfer in either direction.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

- [windows-rs 0.62](../sources/normalized/windows-rs-0.62.md), retrieved 2026-12-21

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created from static reading; no build, no import smoke test.
