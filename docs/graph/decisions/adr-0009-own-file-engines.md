---
status: accepted
status_date: 2026-11-07
---

# ADR-0009: own-file-engines

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-11-07 (commit `47bb3650`, the first in the history)

## Context

Windows' `IFileOperation` is slow with many small files. The header of `fastrecycle.rs` gives 47 s in
Explorer's engine against 0.2 s for 20,000 files. It also never finishes when no shell window exists.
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
  `fastrecycle.rs`. Several skip themselves without a shell window. Speed tests depend on the machine.

## Alternatives considered

- **Only the shell engine:** rejected for speed, and because it cannot work without a shell.
- Others: not recorded.

## Reversibility

`reversible` for the user: the `fast_file_ops` and `fast_recycle` settings turn the own engines off. `expensive` for
shell mode, which has no other engine (assessed here).

## References

- `crates/rf-win/src/{fastcopy,fastdelete,fastrecycle,engine_guard}.rs`
- `domain.file-management` for the routing table
