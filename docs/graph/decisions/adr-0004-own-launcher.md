---
status: accepted
status_date: 2026-12-08
---

# ADR-0004: own-launcher

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-12-08 (commit `49f2f907`)

## Context

Velopack puts a small stub named after the app at the install root. Windows Defender and other scanners
flagged that stub as a trojan (`Trojan:Win32/Wacatac`, issues 1200 and 1507).

## Decision

Ship our own small launcher, `crates/rf-launcher`, in place of Velopack's stub.

## Consequences

- `vpk` has no option for this. `scripts/vpk-sign.ps1` uses its signing hook to swap the file while
  packing, so a new `vpk` can break the swap.
- The launcher must keep the stub's contract: start `Update.exe start` and pass the arguments on.
- Check that would fail on a silent reversal: the step "Check that our launcher was packed" in
  `release.yml`, which compares file hashes. It runs only during a release.

## Alternatives considered

- **Velopack's own stub:** rejected because scanners flag it.
- Others: not recorded.

## Reversibility

`reversible` (assessed here): drop the hook. Installed copies get the change with their next update.

## References

- `crates/rf-launcher/src/main.rs`, `scripts/vpk-sign.ps1`, `.github/workflows/release.yml`
