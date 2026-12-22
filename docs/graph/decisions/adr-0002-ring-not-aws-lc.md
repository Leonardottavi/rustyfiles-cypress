---
status: accepted
status_date: 2026-12-13
---

# ADR-0002: ring-not-aws-lc

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-12-13 (commit `c2d985a6`); the same choice for SSH on 2026-12-08 (`1fc79e63`)

## Context

Newer versions of `ureq`, and the default features of `russh`, bring in `aws-lc-rs`, a C library built
with CMake (and NASM). The ARM64 build cannot assume those tools.

## Decision

Keep `ring` as the only cryptography backend: hold `ureq` at `~3.5` and build `russh` without default
features and with `ring`.

## Consequences

- `ureq` stays behind upstream. A security fix that lands only in a later minor needs this decision
  opened again.
- A dependency update can bring `aws-lc-rs` back through a transitive feature. It happened on 2026-12-16
  (`a948c6ce`) and was taken back (`b288ab00`).
- `aws-lc` is not in the root `Cargo.lock` today. `crates/rf-mac` has its own lockfile, which only
  Velopack's looser requirement holds back, so an update there could bring it in (inference).
- Check that would fail on a silent reversal: none directly. `deny.toml` does not ban the crate; the
  ARM64 build in CI is the nearest signal, and only if the runner lacks the tools.

## Alternatives considered

- **`ureq` 3.6 with `aws-lc-rs`:** rejected because of CMake on ARM64 (`crates/rf-app/Cargo.toml`).
- Others: not recorded.

## Reversibility

`reversible` (assessed here): a version line and a feature flag.

## References

- `crates/rf-app/Cargo.toml` (`ureq`), `crates/rf-win/Cargo.toml` (`russh`)
- Library pages: `../libraries/ureq.md`, `../libraries/russh.md`, `../libraries/rustls.md`
