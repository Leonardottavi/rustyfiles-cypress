---
status: accepted
status_date: 2026-11-29
---

# ADR-0003: static-c-runtime

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-11-29 (commit `8ea3d3bb`)

## Context

On a Windows without the Visual C++ runtime, such as a fresh virtual machine or an ARM64 PC, the program
did not start: `vcruntime140.dll` was missing, then error 0xc000007b (issue 448).

## Decision

Link the C runtime into every program with `+crt-static` for both MSVC targets.

## Consequences

- The installer needs no runtime package.
- Each binary carries its own copy of the runtime, so memory and handles of the C runtime must not cross
  between our DLL and a host program (general consequence, not stated in the source).
- A runtime fix reaches users only with a new build (same).
- A build with its own `RUSTFLAGS` variable replaces the flags of `.cargo/config.toml` and silently loses
  this one (Cargo behaviour, not tested here).
- Check that would fail on a silent reversal: none found.

## Alternatives considered

Not recorded.

## Reversibility

`reversible` (assessed here): two lines in one file.

## References

- `.cargo/config.toml`
