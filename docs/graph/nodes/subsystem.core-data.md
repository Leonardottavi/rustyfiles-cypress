---
id: subsystem.core-data
tier: 2
kind: subsystem
title: core-data — rf-core and rf-convert, the platform-independent rules and the file converter
repo: crates/rf-core
owns:
  - core-data.crate-map
  - core-data.placement-rule
  - core-data.converter-rules
requires:
peers:
  - crosscut.data-integrity
  - domain.file-management
  - subsystem.app-features
  - subsystem.cross-platform
  - subsystem.media
  - expertise.image
libraries:
  - image
load_when:
  - "rf-core, rf-convert"
  - "convert a file, picture conversion, audio conversion, document conversion, table conversion, converter format"
  - "sort order, natural sort, name filter, rename plan, bulk rename rules, folder organizer rules, organizer plan"
  - "folder compare, file diff, calendar parser, text encoding detection, colour tags"
est_tokens: 620
---

# core-data

## What this is

`rf-core` holds the rules that need no operating system: what a listing, a sort, a rename or an
organizer run is. `rf-convert` turns pictures, audio, documents, tables and text into other formats.
The other shared crates have their own nodes: `subsystem.archives`, `subsystem.ferry`,
`subsystem.settings`, `subsystem.interface-texts`.

## What you must know

**Placement.** A rule goes here; its effect on the operating system goes in `rf-win`, with twins in
`rf-linux`. `rf-core` is also compiled into the macOS app.

| Part | Start at |
|---|---|
| Listing model, sort, filter | `crates/rf-core/src/{entry,sort,sortkeys,namefilter}.rs` |
| Bulk rename, organizer | `rename.rs` `compute`, `plan`; `organize/plan.rs`, protections in `organize/safety.rs` |
| Folder and file compare | `treecompare.rs`, `filediff.rs` |
| Text loading, calendar, JPEG thumbnail, media length | `textload.rs`, `ical.rs`, `dcjpeg.rs`, `media_duration.rs` |
| Own desktop's model, tags, clipboard history | `desktop/`, `tags.rs`, `cliphist/` |
| Saved-file helpers | `lib.rs:40,49`, described in `data/local-state-files.md` |
| Converters | `crates/rf-convert/src/lib.rs:162,260`, `audio.rs`, `doc.rs`, `table.rs` |

**The converter never replaces a file** (`rf-convert/src/lib.rs:367` `write_new`). Audio decoding runs in
a helper process, because release builds abort on panic. Video conversion is in `rf-win`.

## Sharp edges

From static reading on 2026-12-21, not reproduced.

- `rf-core` keeps process-wide values the app sets at start: units, date style, collation, translator
  (`format.rs`, `sort.rs`). Tests that change them affect each other.
- The project's own MP3 encoder in `rf-convert` has no caller yet.
- Most modules were surveyed by module docs and symbols, not read in full.

## Where the code is

`crates/rf-core`, `crates/rf-convert`; property tests in `rf-core/tests/`, model-checking proofs in
`rf-core/src/proofs.rs`.

## Neighbours

- `crosscut.data-integrity`: when a rule decides what is written or replaced.
- `domain.file-management`: vocabulary and invariants of file operations.
- `subsystem.app-features`: the callers.
- `subsystem.cross-platform`: when a public item changes.
- `subsystem.media`: `rf-jxl`, used by the converter, and video playback.
- `expertise.image`: decoding and writing pictures.
