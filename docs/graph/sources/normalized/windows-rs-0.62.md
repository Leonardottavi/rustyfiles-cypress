---
source-title: windows-rs 0.62 (windows, windows-core, windows-implement) API and release notes
source-url: https://docs.rs/windows-core/0.62.2/windows_core/
source-maintainer: Microsoft (microsoft/windows-rs)
source-version-coverage: "windows 0.62.2, windows-core 0.62.2, windows-implement 0.60.2; release notes 69, 70, 101"
retrieved: 2026-12-21
license: MIT OR Apache-2.0 (repository)
raw: withheld — retrieved through a summarising web fetch, so no page file was held; the brief forbids downloading
reliability: official
---

# windows-rs at the locked versions

Other sources used:
- https://docs.rs/windows-implement/0.60.2/windows_implement/attr.implement.html
- https://docs.rs/windows-implement/0.60.2/src/windows_implement/lib.rs.html
- https://docs.rs/windows-core/0.62.2/windows_core/struct.ComObject.html
- https://docs.rs/windows-core/0.62.2/windows_core/trait.Interface.html
- https://docs.rs/crate/windows/0.62.2
- https://github.com/microsoft/windows-rs/releases (tags 69, 70, 101)
- https://github.com/microsoft/windows-rs (licences)
- https://doc.rust-lang.org/reference/panic.html (unversioned, as published on the retrieval date)

## Pins (Cargo.lock)

windows 0.62.2, windows-core 0.62.2, windows-implement 0.60.2, windows-interface 0.59.3,
windows-result 0.4.1, windows-strings 0.5.1, windows-registry 0.6.1, windows-collections 0.3.2.
The lock also holds windows-link and windows-sys 0.101.0 beside older majors.

## Release facts

- Release 69 (2025-09-04): windows 0.62.0 and windows-core 0.62.0, a metadata refresh. The one
  item flagged as breaking is windows-link 0.2.0, which stopped overwriting the ABI.
- Release 70 (2025-09-25): windows 0.62.1, on the newest windows-implement.
- windows 0.62.2 is dated 2025-10-06 on docs.rs and was not yanked.
- docs.rs lists 0.101.0 (2026-11-30) as newest.

## Authoring COM objects

- `#[implement(IFoo, IBar)]` on a struct; the interface methods are implemented on the
  generated `Foo_Impl` type (`impl IFoo_Impl for Foo_Impl`). `value.into()` yields the interface.
- `Agile` defaults to `true` and then `IAgileObject` and `IMarshal` are implemented
  automatically. An object with apartment-bound state must say `Agile = false`.
- `TrustLevel` accepts `Partial` or `Full` (reported by `IInspectable::GetTrustLevel`).
- The `Agile` default is stated only in the macro source; its rendered doc page is one line.

## Lifetimes and pointer ownership

- `ComObject<T>` is a counted pointer to a boxed object. `get_mut` and `take` succeed only when
  it holds the sole reference (`take` returns `Err(self)` otherwise).
- `into_interface` consumes without touching the count; `to_interface` returns a new counted
  reference; `cast` always calls `QueryInterface`.
- `as_raw` leaves ownership with the wrapper. `into_raw` gives it up: the caller must release.
- `from_raw` (unsafe) takes ownership: the pointer must be owned by the caller and valid.
- `from_raw_borrowed` (unsafe) borrows: valid only as long as the raw pointer is.
- windows-core offers `AgileReference` for carrying a COM reference across threads.

## Panics at the ABI boundary (Rust reference)

- Unwinding with the wrong ABI (`"C"`, `"system"` and other non-unwinding ABIs) is listed as
  undefined behavior. A `panic=abort` build aborts the process and cannot be recovered.
- Project observation, not upstream: the release profile sets `panic = "abort"` (Cargo.toml),
  so by the reference's definition a panic in the in-process dialog DLL ends the host program.

## Upgrade hazards (release 101, NOT the pinned version)

- COM implementations now require `'static + Send + Sync`.
- `VARIANT` and `PROPVARIANT` no longer clear themselves on drop.
- `Weak` is no longer `Send` or `Sync`.
- Animation and composition APIs were removed from `windows`; MSRV becomes 1.85.
- Newer metadata moves to `windows-default`; `windows` keeps the old baseline.
Code written for 0.101 samples does not transfer to 0.62, and the reverse.

## Advisories

- RUSTSEC-2022-0008 (`windows`, informational, unsound: delegates lacked `Send`) is fixed from
  0.32.0 and does not reach the pins.
- A web search found no advisory for `windows` or `windows-core` 0.62. It was a search, not a
  run of `cargo audit` or `cargo deny` against the lock.

## Not retrieved

A windows-rs safety guide or "do not" list: none was found. The `windows-core` `Error`/`Result`
pages and `windows-interface` docs were not read.
