# Rust: the standard and this project's stance

Read statically on 2026-12-21; nothing was built or run. Counts are text searches over `crates/`.
Pins and build profiles: [libraries/rust.md](../libraries/rust.md).

## The standard

From the [Edition Guide](../sources/normalized/rust-edition-2024.md), the
[std docs, the Book and the API Guidelines](../sources/normalized/rust-errors-unsafe-api.md) and the
[testing chapters](../sources/normalized/rust-testing.md).

1. Every `unsafe` block or impl carries a `// SAFETY:` comment saying why the contract holds there;
   every `unsafe fn` has a `# Safety` section. Keep blocks small.
2. An `unsafe fn` body still needs explicit `unsafe {}` blocks (`unsafe_op_in_unsafe_fn`).
3. Do not call `std::env::set_var` in a multi-threaded program outside Windows. Do not take references
   to `static mut`.
4. Return `Result` for anything expected to fail, bad input included. Panic only on a broken contract.
5. Edition 2024 drops `if let` and tail-expression temporaries earlier. The compiler only warns, so
   review lock guards by hand.
6. Tests in one binary share the process's environment and folders and run in parallel. Cargo stops at
   the first failing test binary; use `--no-fail-fast` before calling the rest green. A filter that
   matches nothing still exits 0.

## Where this project stands

| Point | Stance | Evidence |
|---|---|---|
| 1 SAFETY comments | partly met | about 3,080 `unsafe` sites against about 350 lines with `SAFETY`; `rf-shellguard` and `rf-dialog/src/ipc.rs` annotate, much of `rf-dialog/src/lib.rs` and `rf-elevate/src/win.rs` does not |
| 2 explicit blocks | met by the edition's lint, switched off in one crate | `crates/rf-glass/src/lib.rs:64` allows `unsafe_op_in_unsafe_fn` |
| 3 `set_var` | only tests and examples call it; the Linux tests are the unsound case | `crates/rf-linux/src/platform.rs:468`, `:5305` |
| 3 `static mut` | only an example | `crates/rf-win/examples/glass_session_cost.rs:102` |
| 4 errors | `anyhow` in programs, `thiserror` for typed errors; `unwrap` is denied in one crate only | `crates/rf-shellguard/src/lib.rs:17` |
| 6 tests | CI runs `cargo test --workspace` without `--no-fail-fast` | `.github/workflows/ci.yml:22` |

Beyond the standard: Kani proofs on `rf-core`, five nightly fuzz targets, and property tests.

## Departures

- **No rustfmt, on purpose.** The tree is not formatted and a reformatted file cannot be reviewed
  (`AGENTS.md`). Never run `cargo fmt`.
- **No clippy gate.** No reason is recorded.
- **`catch_unwind` as a guard.** The release build aborts on panic, so calls around decoders and in the
  elevated helper protect only debug and test builds. From static reading, not reproduced. Code that must
  survive a bad file runs in a helper process (`crates/rf-app/src/video_thumb_helper.rs`).

## What was not measured

Points 5 and 6 at the level of single tests; whether each `unsafe` block is sound; panics reachable from
untrusted input; API naming; the crates' own error types.
