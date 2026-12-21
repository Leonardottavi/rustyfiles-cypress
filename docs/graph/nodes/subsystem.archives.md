---
id: subsystem.archives
tier: 2
kind: subsystem
title: archives — rf-archive, listing, extracting, creating and editing archives
repo: crates/rf-archive
owns:
  - archives.engines
  - archives.extraction-invariants
  - archives.password-errors
requires:
peers:
  - crosscut.data-integrity
  - crosscut.trust-boundaries
  - domain.file-management
  - subsystem.cross-platform
  - expertise.zip
  - expertise.sevenz-rust2
libraries:
  - zip
  - sevenz-rust2
load_when:
  - "rf-archive"
  - "archive, archive extraction, extract an archive, extracting an archive, archive bug, archive format, create an archive, edit an archive"
  - "zip extraction, extract a zip, unzip, create zip, 7z archive, rar archive, tar archive, iso image, WinRAR"
  - "archive password, extraction limit, archive member name, zip slip, zip bomb"
est_tokens: 850
---

# archives

## What this is

`rf-archive` reads, extracts, creates and edits archives for the Windows, Linux and macOS apps. Every
function blocks: call it off the interface thread.

## What you must know

**Formats and engines.** The header of `crates/rf-archive/src/lib.rs` has the format table.

| Work | Engine |
|---|---|
| Read 7z | the project's own `rarchive` first (`own_archive`, `:1590`); `sevenz-rust2` only when that cannot do all of it |
| Read RAR | `rarchive` |
| Create RAR | an installed WinRAR only (`winrar.rs`) |
| Write ZIP | the crate's own parallel writer (`zipwrite.rs`) |
| Write 7z | `sevenz-rust2` |

A 7z reading bug is therefore looked for in `own.rs` and `rarchive` before the library.

**Extraction invariants** (`lib.rs`). Every new path through an extractor keeps all of them.
- `sanitize` (`:637`) refuses absolute names, `..`, NUL and names that are only dots or spaces. It
  rewrites characters Windows forbids, such as a colon, and device names.
- `unlinked` (`:512`) stops a member from being written through a link inside the destination.
- An existing file is kept, the new one becoming `name (2)`, unless the user chose otherwise (`Taken`,
  `:141`).
- `Options::max_bytes` (`:133`) bounds what is written. `None` means no limit and is only for an
  extraction the user asked for; automatic extraction must set it
  (`crates/rf-app/src/archive_view.rs:964`).
- An edit writes a `.part` file and renames it, so an error or a cancel keeps the original
  (`edit.rs`).

**Errors the callers look for.** `PasswordError` (required or wrong) and `Cancelled` are found with
`downcast_ref` (`lib.rs:91-120`), also by the macOS bridge. Do not wrap them in a plain message.

## Sharp edges

From static reading on 2026-12-21, not reproduced.

- `max_bytes` is held in a thread-local (`lib.rs:1183`): a writer on another thread must be handed the
  limit (`:1739`).
- Two members can want one name after rewriting or by letter case; the second then becomes `name (2)`
  (inferred from `unique_path`).
- The pinned 7z library lacks later upstream size and link hardening. Whether our checks cover the
  fallback is not audited; see `libraries/sevenz-rust2.md`.
- The file header says "Windows-only", but the crate has non-Windows code and the macOS app uses it.
- The format readers were surveyed by module docs and symbols, not read in full.

## Where the code is

`crates/rf-archive/src/`: `lib.rs` (list, extract, create), `edit.rs`, `convert.rs`, `own.rs`, `rar.rs`,
`winrar.rs`, `zipwrite.rs`, `volume.rs`. Browsing archives as folders:
`crates/rf-app/src/archive_view.rs`. Mac bridge: `crates/rf-mac/src/archive.rs`.

## Neighbours

- `crosscut.data-integrity`: what else must not be lost when files are replaced.
- `crosscut.trust-boundaries`: a hostile archive, and the RAR password in the process list.
- `domain.file-management`: how a user meets archives.
- `subsystem.cross-platform`: when a public item here changes.
- `expertise.zip`, `expertise.sevenz-rust2`: when the library itself is in play.
