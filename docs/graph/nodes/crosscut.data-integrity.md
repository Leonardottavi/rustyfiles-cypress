---
id: crosscut.data-integrity
tier: 2
kind: crosscut
title: data-integrity — what must never be lost or overwritten, in file operations, archives and saved state
repo: crates/rf-win/src/fileops.rs
trust: true
owns:
  - data-integrity.menu
  - data-integrity.operation-invariants
  - data-integrity.extraction-invariants
  - data-integrity.state-invariants
  - data-integrity.known-gaps
requires:
  - domain.file-management
peers:
  - crosscut.trust-boundaries
  - subsystem.windows-integration
  - subsystem.core-data
  - subsystem.app-features
  - expertise.local-state-files
artifacts:
  - decisions/adr-0008-settings-merge-save.md
load_when:
  - "data loss, overwrite, lost file, partial copy"
  - "copy verify, move across drives, resume a copy, journal"
  - "extract an archive safely, zip slip, zip bomb"
  - "corrupt settings, settings lost, save settings, atomic write"
  - "crates/rf-win/src/fileops.rs, crates/rf-win/src/engine_guard.rs, crates/rf-win/src/fast*.rs, crates/rf-win/src/recycle*.rs"
  - "crates/rf-win/src/journal.rs, crates/rf-win/src/rotate.rs, crates/rf-win/src/organize.rs, crates/rf-win/src/vfiles.rs, crates/rf-win/src/portable.rs"
  - "crates/rf-archive/**, crates/rf-settings/**, crates/rf-linux/src/ops.rs"
  - "crates/rf-app/src/ops.rs, crates/rf-app/src/status_center.rs, crates/rf-app/src/undo.rs, crates/rf-app/src/*_rename.rs"
  - "crates/rf-app/src/archive_view.rs, crates/rf-app/src/conflict_dialog.rs, crates/rf-app/src/organizer/**, crates/rf-app/src/bookmarks.rs"
  - "crates/rf-app/src/tags.rs, crates/rf-app/src/layouts.rs, crates/rf-app/src/settings_transfer.rs"
  - "crates/rf-core/src/rename.rs, crates/rf-core/src/recycle_bin.rs, crates/rf-core/src/freedesktop_trash.rs, crates/rf-core/src/tags.rs"
  - "crates/rf-core/src/organize/**, crates/rf-core/src/desktop/store.rs, crates/rf-convert/src/lib.rs"
  - "crates/rf-nearby/src/transfer.rs, crates/rf-nearby/src/trust.rs, crates/rf-nearby/src/identity.rs"
est_tokens: 1400
---

# data-integrity

## What this is

The promises the program makes about the user's data and its own saved state, and the places where a
promise is not kept. A change under the paths in `load_when` takes the security pass.

## What you must know

**File operations.**

| Invariant | Held by |
|---|---|
| A cross-volume move deletes a source file only after its copy checks out; the default check compares metadata, not content | `crates/rf-win/src/fastcopy.rs:1009` `check` |
| Replace copies to a temporary name and swaps at the end, so a failed or cancelled copy keeps the old file | `fastcopy.rs` |
| The copy plan is on disk before the first byte; an interrupted copy resumes and re-checks finished files | `journal.rs`, `fastcopy.rs` `interrupted`, `resume` |
| A move from FTP or a device deletes sources only after everything arrived | `crates/rf-app/src/status_center.rs:1164` |
| Permanent delete removes a link or junction, never its target | `fastdelete.rs` |
| A delete to the bin never becomes permanent without a question | `fileops.rs` `recycle_asking` (issue 3806) |
| "No" to an engine question is final and is not retried | `fileops.rs` `quietly` (issue 2832) |
| A closed conflict dialog answers "none", so the copy never waits for ever | `conflict_dialog.rs:194` |
| Converters write a new file and never replace one | `crates/rf-convert/src/lib.rs:367` `write_new` |

The app answers "yes" to every engine question on a recycle (`recycle_flags`), so items the bin will
not take must be set aside before the engine sees them. `FOF_WANTNUKEWARNING` was measured by the
project and changes nothing.

**Archives** (`crates/rf-archive/src/lib.rs`).
- `sanitize` refuses absolute names, `..`, NUL and names that are only dots or spaces. It rewrites
  characters Windows forbids and device names.
- `unlinked` stops a member from being written through a link inside the destination.
- An existing file is kept (`name (2)`) unless the user chose Replace (`Taken`).
- `Options::max_bytes` bounds what is written. `None` means no limit and is only for an extraction the
  user asked for. Automatic extraction must set it (`archive_view.rs:964`).
- An edit of an archive writes a `.part` file and renames it.

**Ferry.** A file keeps the name `.ferrying` until its BLAKE3 hash matches.

**Saved state.**
- One process must not undo another's settings change; the write rule is in `subsystem.core-data`.
- A versioned store (`organizer.json`, `desktop-layout.json`) with a newer version is never replaced
  by an empty one.
- An unreadable file is set aside before a store starts empty. The helpers, formats and locations are
  in `data/local-state-files.md`; the writers compared with the standard are in
  `best-practices/local-state-files.md`.

## Sharp edges

All 2026-12-21, from static reading, not reproduced.

- **Possible loss:** `crates/rf-win/src/rotate.rs:140-142` replaces a picture with `ReplaceFileW`, no
  backup name, and deletes the temporary on any error. By Microsoft's page, error 1176 can leave the
  temporary as the only copy.
- `crates/rf-nearby/src/trust.rs:29` reads a corrupt trust list as empty and later overwrites it;
  `identity.rs:24` makes a new identity if either key file cannot be read. Both lose all pairings.
  `crates/rf-app/src/hd_history.rs:42-56` (download history) and
  `macos/Sources/RustyFiles/Bookmarks.swift:76-90` (all Mac bookmarks) read a damaged file the same way.
- `max_bytes` lives in a thread-local: a writer on another thread must be handed the limit
  (`rf-archive/src/lib.rs:1183,1739`).
- A plain copy is not verified by default (`copy_verify` is off, `rf-settings/src/lib.rs:2695`).
- Two archive members can want one name after rewriting or by letter case; the second then becomes
  `name (2)` (inferred from `unique_path`).
- The pinned 7z library lacks later upstream size and link hardening. Whether our checks cover it is
  not audited; see `libraries/sevenz-rust2.md`.
- Undo is in memory. Undo of a delete needs the item to be in the bin still.

## Leaves

- `decisions/adr-0008-settings-merge-save.md`: load when settings saving or a second writer is touched.

## Neighbours

- `domain.file-management`: which engine runs an operation (loaded with this node).
- `subsystem.windows-integration`: threads and the shell engine.
- `subsystem.core-data`: archive, organizer and settings engines.
- `expertise.local-state-files`: the general rules for writing a state file.
- `crosscut.trust-boundaries`: hostile archives and peers.
