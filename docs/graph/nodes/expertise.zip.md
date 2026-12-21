---
id: expertise.zip
tier: 2
kind: expertise
origin: project
title: zip — when the zip crate expertise is in play, and what it composes
owns:
  - zip.applicability
  - zip.composition
requires:
  - expertise.rust
peers:
  - expertise.sevenz-rust2
  - subsystem.core-data
  - crosscut.data-integrity
  - crosscut.trust-boundaries
composes:
libraries:
  - zip
artifacts:
load_when:
  - "zip crate, zip archive, zip file, ziparchive, zipwriter, zip entry, zip slip, zip bomb"
  - "**/zipwrite.rs, crates/rf-archive/src/*"
est_tokens: 300
---

# zip — when this expertise is in play

## In play for

Reading, writing and editing ZIP files, and everything that is a ZIP inside: office documents, app packages,
themes, add-on downloads.

## What goes wrong without it

- An entry's name is joined to a folder, or the crate's own extraction is called, and the project's checks on
  names, links and overwriting are bypassed.
- A copy made without the user asking has no byte limit, and a crafted file fills the disk.
- Output of an encrypted entry is kept although its authentication failed at the end.
- A method outside the enabled features is assumed to open.

## Composition

Nothing: this is a leaf expertise.
`expertise.sevenz-rust2` is a neighbour, for the other archive format.

## Version in play

`libraries/zip.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/zip.md`. There is no best-practices page.
