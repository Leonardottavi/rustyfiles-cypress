---
source-title: The Book 11.3 Test Organization; The Cargo Book, cargo test
source-url: https://doc.rust-lang.org/book/ch11-03-test-organization.html ; https://doc.rust-lang.org/cargo/commands/cargo-test.html
source-maintainer: The Rust Project
source-version-coverage: "current stable as served on 2026-12-21; unversioned URLs"
retrieved: 2026-12-21
license: see source
raw: withheld — WebFetch returned a summary, no whole page held
reliability: official
---

# Rust testing idiom

## Layout
- Unit tests: `#[cfg(test)] mod tests` next to the code, `use super::*;`, may test private items.
- Integration tests: `tests/*.rs`, each file its own crate, public API only.
- Shared helpers go in `tests/common/mod.rs`; `tests/common.rs` would become a test target.
- Integration tests can import library crates only. A binary-only crate keeps logic in `lib.rs`.
- Cargo sets `CARGO_BIN_EXE_<name>` for integration tests.

## Running
- `cargo test [cargo flags] [filter] [-- harness flags]`; filter is a name substring.
- Selection: `-p <pkg>`, `--workspace`, `--exclude` (needs `--workspace`), `--lib`, `--test <name>`,
  `--doc` (not combinable with other target flags), `--all-targets` (does not include doc tests).
- Harness: `--test-threads N`, `--no-capture`. `-j` controls build jobs only.
- Unit and integration tests run with the package root as working directory.
- Test binaries run one after another; tests inside one run in parallel.

## Pitfalls
- Cargo stops at the first failing test binary; later ones do not run. Use `--no-fail-fast` before
  calling the rest green.
- Parallel tests in one binary share process state (environment, current directory, config
  directory). `set_var` in tests falls under the safety rule in `rust-edition-2024.md`.
- A filter that matches nothing still exits 0 with 0 tests run (libtest behaviour, not from these
  pages): check the pass count.
