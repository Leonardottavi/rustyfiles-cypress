---
status: accepted
status_date: 2026-11-19
---

# ADR-0001: vendored-velopack

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-11-19 (commit `6a174bdd`)

## Context

Behind a proxy, a filter or a company network that adds its own root certificate to Windows, the update
check failed with "invalid peer certificate: UnknownIssuer" (issue 121). Velopack's client trusted only
the roots built into the program.

## Decision

Use a changed copy of the `velopack` crate in `vendor/velopack`, through `[patch.crates-io]`, whose HTTP
agent trusts the Windows certificate store.

## Consequences

- An upgrade is manual: copy the new crate, then make every change in `vendor/velopack/VENDORED.md`
  again. Its title says three changes; the text lists more (delta progress, User-Agent and refusal
  reason, `zip` 9, the "preparing" signal), and the shared HTTP agent (issue 3752) in `download.rs` is
  not in it. Compare the sources as well as the list.
- The crate, the vendored copy and the `vpk` tool in `release.yml` must be the same version.
- The copy is outside the workspace, so `cargo test --workspace` does not run its tests.
- Check that would fail on a silent reversal: removing the patch should break the build, because
  `crates/rf-app/src/installer.rs:564` uses `velopack::PROGRESS_PREPARING`, which only the copy has
  (inference). None was found that notices a lost certificate-store change inside the copy.

## Alternatives considered

- **The crate from crates.io:** rejected because it does not let the TLS roots be chosen. `VENDORED.md`
  names this as the exit: drop the folder and the patch line once it does.
- Others: not recorded.

## Reversibility

`reversible` (assessed here, not in the source): remove the patch line, once upstream offers the setting.

## References

- `vendor/velopack/VENDORED.md`, `Cargo.toml` `[patch.crates-io]`
- Library page: `../libraries/velopack.md`
