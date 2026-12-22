---
source-title: The Rust Edition Guide, Rust 2024 chapters
source-url: https://doc.rust-lang.org/edition-guide/rust-2024/index.html
source-maintainer: The Rust Project
source-version-coverage: "edition 2024 (stabilised in 1.85.0); guide pages unversioned, read 2026-12-21"
retrieved: 2026-12-21
license: see source (MIT OR Apache-2.0 expected for Rust docs; not checked on the pages)
raw: withheld — WebFetch returned a summary, no whole page held
reliability: official
---

# Rust edition 2024: what changes for code in this tree

Pin: workspace `edition = "2024"`, resolver 3 (root `Cargo.toml`). No `rust-toolchain*` file and no
`rust-version` seen in the root manifest; CI uses `stable`. The toolchain on this machine is 1.99.0.

Each item links a chapter under `https://doc.rust-lang.org/edition-guide/rust-2024/`. The list is the
chapters read, not the whole guide (the index pages list no chapters).

## Unsafe
- `unsafe_op_in_unsafe_fn` warns by default: an `unsafe fn` body needs explicit `unsafe {}` blocks.
  (`unsafe-op-in-unsafe-fn.html`)
- `extern` blocks must be `unsafe extern`; items may be marked `safe`, unmarked items are unsafe.
  `cargo fix` adds the keyword but cannot check signatures. (`unsafe-extern.html`)
- `no_mangle`, `export_name`, `link_section` must be written `#[unsafe(...)]`. The guide writes a
  SAFETY comment with them. (`unsafe-attributes.html`)
- `std::env::set_var`, `remove_var`, and Unix `CommandExt::before_exec` are unsafe. Auto-migration
  only wraps them with a TODO; it is not an audit. (`newly-unsafe-functions.html`)
- Std safety rule for `set_var` (https://doc.rust-lang.org/std/env/fn.set_var.html): sound on
  Windows always and in single-threaded programs; in multi-threaded programs on other systems the
  only sound option is not to call it. To set a child's variable use `Command::env`.
- References to `static mut` (implicit ones too) are denied by `static_mut_refs`. Preferred order:
  pass state, atomics, `Mutex`/`RwLock`, `LazyLock`/`OnceLock`, then `&raw const`/`&raw mut`.
  (`static-mut-references.html`)

## Drop order (silent behaviour changes)
- `if let` scrutinee temporaries drop before `else`. A rewrite to `match` restores the old lifetime
  and can bring back a lock-held deadlock. (`temporary-if-let-scope.html`)
- Tail-expression temporaries drop before the block's locals. `cargo fix` only warns
  (`tail_expr_drop_order`); review by hand. (`temporary-tail-expr-scope.html`)

## Types and names
- Return-position `impl Trait` captures all in-scope lifetimes unless `use<..>` narrows it.
  (`rpit-lifetime-capture.html`)
- `gen` is reserved. (`gen-keyword.html`)
- Never-type fallback: the chapter as served says the change is no longer edition specific and that
  from Rust 1.100 the fallback is `!` on all editions. CI's `stable` may be newer than the local
  1.99.0, so code leaning on a `()` fallback can differ between them. Not verified against 1.100
  release notes. (`never-type-fallback.html`)

## Cargo
- Edition 2024 implies resolver 3: dependency selection considers `rust-version`
  (`incompatible-rust-versions = "fallback"`). A virtual workspace must set `resolver` itself (this
  one does). The guide advises also testing against latest dependencies in CI. (`cargo-resolver.html`)
