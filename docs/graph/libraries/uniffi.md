# Library: uniffi

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 0.32 | 0.32.2 (all `uniffi_*` crates) | `crates/rf-mac` | feature `cli`; locked in `crates/rf-mac/Cargo.lock`, not the root lock |

- **Name:** UniFFI
- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/mozilla/uniffi-rs
- **Lockfile / manifest line:** `crates/rf-mac/Cargo.toml:30`, `crates/rf-mac/Cargo.lock:2626`
- **License:** MPL-2.0
- **Maintenance signal:** 0.32.2 published 2026-09; 0.33.0 exists
- **Last reviewed:** 2026-12-21 by docs-librarian

## 1. Role in this project

Exposes `rf-mac`, the Rust core of the macOS app, to Swift.

## 2. Install

`macos/build.sh` builds the library, then runs the crate's own `uniffi-bindgen` binary in library mode
and copies the result into the Swift package (discovered, not executed):

```sh
cargo run --release --manifest-path crates/rf-mac/Cargo.toml --target-dir target/mac --bin uniffi-bindgen -- \
  generate --library target/mac/release/librf_mac.dylib --language swift --out-dir target/mac/uniffi-swift
```

There is no `uniffi.toml`.

## 3. Used API surface

- `uniffi::setup_scaffolding!()` (`crates/rf-mac/src/lib.rs`), proc macros only, no UDL.
- `#[uniffi::export]`, `#[uniffi::constructor]`, and derives `Object`, `Record`, `Enum`, `Error`.
- One foreign trait, `FerryListener`, with `#[uniffi::export(with_foreign)]` (`src/ferry.rs:228`),
  implemented in Swift by `FerryEvents` (`macos/Sources/RustyFiles/Ferry.swift:412`).

## 4. Project idioms

- A listing stays in Rust as an `Object`; Swift asks for one row at a time (`Folder::item`), so a large
  folder never crosses as one array.
- Formatting of sizes, dates and kinds is left to Swift.
- Errors are `thiserror` enums deriving `uniffi::Error`.
- Shared state uses `Mutex` or `RwLock`; UniFFI allows no `&mut self`.

## 5. Pitfalls and sharp edges

- 2026-12-21, listener methods return no `Result`: the manual says an unexpected foreign error then
  panics Rust. `FerryListener` is called from Ferry's own threads.
- 2026-12-21, panics: in an exported function that does not return `Result`, a Rust panic is a fatal
  crash of the app; in a throwing one it is an opaque error.
- 2026-12-21, cancelling: cancelling a Swift task does not cancel Rust work. Provide a cancel method.
- 2026-12-21, attribute spelling: the code writes `with_foreign`; the retrieved manual shows
  `export(foreign)`. Whether the older spelling is deprecated is not recorded.
- 2026-12-21, `#[cfg]`: put it above a separate `#[uniffi::export]` block, never inside one.
- Do not set `omit_checksums`: a binding and library from different builds would then go unnoticed.

## 6. Deprecations in this version

Since 0.32.0 `--config` expects a global config file. This project passes none.

## 7. Security

- **Advisory feed:** the repository's GitHub advisories
- **Known CVEs affecting this pin:** GHSA-mrxp-mvfr-53r7 (moderate; 0.26.0 to 0.32.2, fixed in 0.33.0), a
  use-after-free in generated **Kotlin** bindings. This project generates only Swift, which the advisory
  does not name.
- **Watcher:** none recorded; CI's `cargo-deny` job runs on the root manifest

## 8. Upgrade path

- **Previous pin we ran:** not recorded
- **Next pin we are watching:** 0.33.0, needed before anyone generates Kotlin bindings. Its other changes
  were not retrieved.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

- [UniFFI 0.32](../sources/normalized/uniffi-0.32.md), retrieved 2026-12-21

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created from static reading; no build, no import smoke test.
