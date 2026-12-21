---
id: expertise.rust
tier: 2
kind: expertise
origin: project
title: rust — when Rust expertise is in play, and what it composes
owns:
  - rust.applicability
  - rust.composition
  - rust.testing-idiom
requires:
composes:
  - expertise.gpui
  - expertise.windows-rs
  - expertise.uniffi
  - expertise.velopack
  - expertise.ureq
  - expertise.quinn
  - expertise.rustls
  - expertise.mdns-sd
  - expertise.russh
  - expertise.filmcraft
  - expertise.image
  - expertise.zip
  - expertise.sevenz-rust2
libraries:
  - rust
artifacts:
  - best-practices/rust.md
load_when:
  - "rust code, rust crate, rust edition, unsafe block, unsafe code, panic abort, catch unwind"
  - "cargo test, cargo build, cargo workspace, cargo profile, cargo lockfile, release profile"
  - "rust test, unit test, integration test, property test, proptest, fuzz target, kani proof, ignored test"
  - "crates/*/tests/*, fuzz/fuzz_targets/*, **/Cargo.toml, **/Cargo.lock"
est_tokens: 1000
---

# rust — when this expertise is in play

## In play for

Every change under `crates/`, `tools/gpustress` and `fuzz/`: the Windows and Linux programs, the
dialog DLL, the guard, the elevated helper, the shared cores, and the macOS bridge `crates/rf-mac`.

## What goes wrong without it

- `cargo fmt` rewrites a tree that is deliberately not rustfmt-formatted, and the diff cannot be reviewed.
- A panic is treated as recoverable. The root workspace's release build aborts, so a panic ends the
  whole process, which for the dialog DLL is another company's program.
- Only the Windows workspace is checked. `crates/rf-mac` and `fuzz/` are separate workspaces with
  their own lockfiles, so a changed public type in a shared crate breaks the Mac build silently.
- x86-only code without a `cfg` breaks the ARM64 build.

## Composition

- `expertise.gpui` — when the task reaches a window, view, entity or component.
- `expertise.windows-rs` — when it calls Win32, COM or WinRT.
- `expertise.uniffi` — when it changes what `rf-mac` exposes to Swift.
- `expertise.velopack` — when it reaches update or install hooks.
- `expertise.ureq` — when it makes an HTTP request.
- `expertise.quinn`, `expertise.rustls`, `expertise.mdns-sd` — when it reaches Ferry's transport,
  certificates or discovery.
- `expertise.russh` — when it reaches SFTP.
- `expertise.filmcraft`, `expertise.image` — when it decodes video, audio or pictures.
- `expertise.zip`, `expertise.sevenz-rust2` — when it reads or writes archives.

## Testing idiom

- **Runner:** `cargo test`, libtest harness. The gates and their commands are in
  `runbooks/verification.md`.
- **Where:** mostly `#[cfg(test)] mod tests` beside the code. `tests/*.rs` exists in `rf-core`,
  `rf-jxl`, `rf-nearby`, `rf-player`, `rf-shellguard` and `rustdecoder`. Property tests:
  `crates/rf-core/tests/properties.rs`. Kani proofs: `crates/rf-core/src/proofs.rs`. Fuzz: `fuzz/fuzz_targets/`.
- **Inputs:** a test calls a pure function with literal values. UI logic is split out so it can be
  tested this way; no test uses `gpui::test`. File tests write a scratch folder of their own.
- **Fixture:** a small committed media or archive file under `crates/<crate>/tests/data/`, or bytes
  the test builds itself. There is no shared fixture framework.
- **Source-scan tests:** `rf-win` and `rf-app` tests read `.rs` files with `include_str!`, so a rename
  or a comment can fail them.
- **What a green run omits:** `#[ignore]`d tests that touch the real PC, tests that skip themselves
  without a shell (`crates/rf-win/src/engine_guard.rs` `not_run_without_shell`), all of `rf-mac`, and
  `rf-linux` on Windows.
- Speed tests depend on the machine: rerun alone, never loosen the limit (`AGENTS.md`).

## Version in play

Edition, resolver, toolchain and lockfiles: `libraries/rust.md`, "Project notes".

## Depth

Build profiles, pins, sharp edges → `libraries/rust.md` · the standard and this project's stance →
`best-practices/rust.md`
