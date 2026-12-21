---
status: accepted
status_date: 2026-11-07
---

# ADR-0009: own-file-engines

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-11-07 (commit `47bb3650`, the first in the history) for copy, move and permanent delete; recycling followed on
2026-11-29 (commit `367976a0`)

## Context

Windows' engine works one file at a time. The header of `fastcopy.rs` in the first commit gives about 200 s
for 20,000 small files against about 10 s for a parallel copy, and leaves the other cases to the shell engine
so that "behavior stays Explorer's where it matters".

Two reasons came later:

- 2026-11-13 (`f5dbeb1c`): in a trial without Explorer, operations through Windows' engine never finished,
  because no shell window existed (`engine_guard.rs`).
- 2026-11-29 (`367976a0`): recycling 20,000 files took 47 s through Windows' engine, where another file manager
  took 0.2 s (header of `fastrecycle.rs`).

The figures are the project's own; they were not measured again here.

## Decision

Copy, move, delete and recycle with own engines where the result is certain, and leave to Windows' engine
the cases where Explorer's behaviour matters.

## Consequences

- Most operations have two paths. A change or a bug may exist in only one of them, so both need a check.
- The own engines carry the data promises themselves: temporary names, the journal, checking before a
  source is deleted (`crosscut.data-integrity`).
- Links, junctions, virtual folders and files that fail go to the shell engine.
- Check that would fail on a silent reversal: tests in `fastcopy.rs`, `fastdelete.rs` and
  `fastrecycle.rs`. Speed tests depend on the machine.

## Alternatives considered

- **Only the shell engine:** rejected for speed; since 2026-11-13 also because it does not finish without a shell.
- Others: not recorded.

## Reversibility

`reversible` for the user: the `fast_file_ops` and `fast_recycle` settings turn the own engines off. `expensive` for
shell mode, which has no other engine (assessed here).

## References

- `crates/rf-win/src/{fastcopy,fastdelete,fastrecycle,engine_guard}.rs`
- `domain.file-management` for the routing table
