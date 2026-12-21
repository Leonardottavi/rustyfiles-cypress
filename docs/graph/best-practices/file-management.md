# File management: the standard and this project's stance

Read statically on 2026-12-21; nothing was run. "Measured" means read in source. The invariants
themselves are in `crosscut.data-integrity`; Windows' own file engine is in
[shell-integration.md](shell-integration.md).

## The standard

From [safe extraction](../sources/normalized/file-management-extraction.md) (CWE-22, CWE-409, OWASP and
others) and [Windows naming rules](../sources/normalized/file-management-windows-names.md) (Microsoft).

1. Check every archive member name, and the final path, before writing. Character rules alone do not
   stop traversal.
2. Check the destination for existing links and junctions.
3. Limit the bytes really written, the number of entries and the memory, not the declared sizes.
4. Handle a full disk, cancel and errors: report or remove partial output.
5. Never overwrite without a decided policy.
6. Refuse or rewrite reserved characters, device names (also with an extension) and a trailing dot or
   space. Reject colons: they name alternate data streams.
7. Compare names without regard to case: two members can collide.

## Where this project stands

All in `crates/rf-archive/src/lib.rs` unless another file is named.

| # | Stance | Evidence |
|---|---|---|
| 1 | Measured: absolute names, `..`, NUL and dot-only names are refused | `sanitize`, line 637 |
| 2 | Measured: a member under an existing link goes to a free name instead; tar links are not created | `unlinked`, line 512; about line 1757 |
| 3 | Measured, partly: bytes written are counted against `max_bytes`, but only previews and copies made without asking set it (`crates/rf-app/src/archive_view.rs:964`). An extraction the user starts has no limit. Listing has its own caps | `Options::max_bytes`, line 133; `LIST_DECODE_MAX`, `LIST_TAR_MAX` |
| 4 | Measured, partly: the member being written is removed on error or cancel. No free-space check was found in the archive code | line 1144 |
| 5 | Measured: a taken name keeps both unless the user chose Replace, which swaps at the end | `Taken`, lines 152-215; `put_over` |
| 6 | Measured: characters and device names are rewritten, colons included | `legal_chars`, line 624; `windows_safe`, line 607 |
| 7 | Measured for files: the file system is asked for the taken name, so a second member becomes `name (2)` | `unique_path`, line 486 |

Ferry applies its own copy of rule 6 to received names (`crates/rf-nearby/src/transfer.rs`). The two
lists differ: superscript device names and `CONIN$` are only in the archive code, `COM0` only in
Ferry's.

## Departures

- **Names are rewritten, not refused.** The source gives the reason: Explorer and 7-Zip do so, and
  refusing stopped the whole extraction (comment above `legal_chars`). Point 7 covers the collision that
  rewriting can cause.
- **No size limit on an extraction the user asked for.** The comment on `max_bytes` shows it is meant
  for automatic extraction; why the user's own has none is not recorded.

## What was not measured

- Whether every archive format goes through `sanitize` and `unlinked`; the readers were not read in full.
- Overlapping-entry zip bombs, entry-count limits outside listing, and nested archives.
- Mark of the Web: a text search of `rf-archive` found no code that passes it on to extracted files.
  Whether another layer does was not checked, and the sources read do not cover it.
- Time-of-check to time-of-use gaps in ordinary copies and moves; no standard on it was retrieved.
- The macOS and Linux operation code.
