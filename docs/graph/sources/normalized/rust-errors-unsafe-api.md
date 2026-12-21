---
source-title: std `unsafe` keyword docs; The Book 9.3; Rust API Guidelines
source-url: https://doc.rust-lang.org/std/keyword.unsafe.html ; https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html ; https://rust-lang.github.io/api-guidelines/checklist.html ; https://rust-lang.github.io/api-guidelines/interoperability.html
source-maintainer: The Rust Project (API Guidelines, Rust library team)
source-version-coverage: "current stable as served on 2026-12-21; unversioned URLs"
retrieved: 2026-12-21
license: see source
raw: withheld — WebFetch returned a summary, no whole page held
reliability: official
---

# Rust: unsafe, errors, API shape

## Unsafe
- `unsafe fn` / `unsafe trait` declare a contract; `unsafe {}` / `unsafe impl` discharge one.
- Give every `unsafe fn`/`trait` a `# Safety` doc section, and every block or impl a `// SAFETY:`
  comment that says why the contract holds there, not what the line does.
- Keep blocks small. A safe wrapper must be sound for every input safe code can pass it; check
  preconditions before the unsafe call. `unreachable_unchecked` is UB, not a panic, if wrong.
- Miri is named as a UB detector. It does not run foreign Windows API calls in general
  (inference, not from these pages; check before relying on it).

## Errors and panics
- Return `Result` by default for anything that can fail; expected failures (bad input, I/O) are not
  panics.
- Panic for contract violations and states the code must not continue in. `expect` with a message
  saying why it cannot fail is for cases verified by inspection; `unwrap`/`expect` suit tests and
  prototypes.
- Error types (C-GOOD-ERR): implement `std::error::Error` + `Send` + `Sync`; never `()`; `Display`
  lowercase, short, no trailing punctuation; do not implement `description()`.
- Implement `From`/`TryFrom`, not `Into`/`TryInto` (C-CONV-TRAITS).
- Document errors, panics and safety on functions (C-FAILURE); destructors never fail (C-DTOR-FAIL).

## Naming (checklist codes)
C-CASE (RFC 430); conversions `as_`/`to_`/`into_` (C-CONV); iterators `iter`/`iter_mut`/`into_iter`;
getters follow Rust convention; arguments carry meaning through types, not `bool`/`Option`
(C-CUSTOM-TYPE).

## Project note
The release profile sets `panic = "abort"` (root `Cargo.toml`): in shipped builds a panic ends the
process and `Drop` cleanup does not run (general Rust behaviour, not from the pages above). The API
Guidelines target published libraries; this workspace sets `publish = false`, so apply them as
style advice, not as a gate.
