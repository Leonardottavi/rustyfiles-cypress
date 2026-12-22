---
source-title: UniFFI 0.32.2 manual, changelog, security advisory
source-url: https://github.com/mozilla/uniffi-rs/blob/v0.32.2/CHANGELOG.md ; https://raw.githubusercontent.com/mozilla/uniffi-rs/v0.32.2/docs/manual/src/ ; https://github.com/mozilla/uniffi-rs/security/advisories/GHSA-mrxp-mvfr-53r7
source-maintainer: Mozilla (mozilla/uniffi-rs)
source-version-coverage: "0.32.2 (manual and changelog read at tag v0.32.2; advisory 0.26.0 - 0.32.2)"
retrieved: 2026-12-21
license: MPL-2.0
raw: withheld — the host's fetch returns a processed rendering, so no byte-level copy exists
reliability: official
---

# UniFFI 0.32.2

## Pin
`crates/rf-mac/Cargo.lock`: `uniffi` 0.32.2 (and the `uniffi_*` crates), published 2026-09;
manifest requirement `0.32` with feature `cli`. Used to expose Rust to a Swift app.
0.32.1 and 0.32.2 are Kotlin-only fixes.

## Advisory GHSA-mrxp-mvfr-53r7 (Moderate, 2026-12-03)
Use-after-free in generated **Kotlin** bindings when an object argument is collected mid-call.
Affects 0.26.0 - 0.32.2; fixed in 0.33.0. Swift bindings are not named as affected. It matters
only if Kotlin bindings are ever generated from this pin: then upgrade first.

## 0.32.0 changes (vs 0.31)
- `--config` expects a global config file; old flat overrides warn and are ignored.
- UDL `[ByRef] bytes` maps to `&[u8]` (was `&Vec<u8>`); Swift call sites unchanged.
- External bindgens: `GlobalConfig` replaces `BindgenPathsLayer::get_config`.
- 0.31: `--lib-file` removed; `*BindingGenerator` types removed (use `uniffi::generate`); method
  checksums changed, so bindings and library must come from the same minor.

## Proc macros
- Proc-macro-only crates call `uniffi::setup_scaffolding!()`; never also `include_scaffolding!`.
- Do NOT put `#[cfg]` inside a `#[uniffi::export]` block (scaffolding is still generated); use a
  separate block with `cfg` above `export`.
- Use library mode for binding generation.

## Objects and types
- Objects live in `Arc` and must be `Send + Sync`; exported traits declare it explicitly.
- No `&mut self` (compile error); use `Mutex`/`RwLock`/atomics, not `RefCell`.
- Nested objects are returned as `Arc<T>`. Foreign release only drops one reference.
- Errors: `E` is an enum (or exported object) implementing `std::error::Error`; `anyhow` needs a wrapper.

## Foreign (callback) traits
- Opt in with `#[uniffi::export(foreign)]` or `(rust, foreign)`; Swift implementations must be `Sendable`.
- Every method returns `Result`; implement `From<uniffi::UnexpectedUniFFICallbackError>`, or an
  unexpected foreign error panics Rust. No reference arguments.
- Rust and foreign objects can form reference cycles; nothing breaks them for you.

## Async
- The foreign side supplies the executor. With `async-trait`, `#[uniffi::export]` goes outside it.
- NO cancellation support: cancelling a Swift task does not cancel the Rust future. Provide an
  explicit cancel method/flag and return an error or empty value.

## Swift
- Generates `.swift`, a C header and a modulemap. Regenerate with every library build.
- Panic in a throwing function: an opaque catchable error. In a non-throwing function: fatal crash.
- Swift 6 `Sendable` support is partial; async generated code does not conform.
- `uniffi-bindgen-swift` takes a built library and `--swift-sources`, `--headers`, `--modulemap`
  (`--xcframework`, `--modulemap-filename`); it ignores `generate_module_map`.
- `[bindings.swift]` keys include `module_name`, `ffi_module_name`, `generate_immutable_records`,
  `omit_argument_labels`, `omit_checksums`. Do NOT enable `omit_checksums` casually: mismatched
  binding/library builds then go unnoticed.
- Xcode: do not add the generated Swift file to Compile Sources when a build rule produces it.

## Policy
No SECURITY.md; private vulnerability reporting is offered on the repository.
