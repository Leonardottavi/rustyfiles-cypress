---
id: expertise.sevenz-rust2
tier: 2
kind: expertise
origin: project
title: sevenz-rust2 — when sevenz-rust2 expertise is in play, and what it composes
owns:
  - sevenz-rust2.applicability
  - sevenz-rust2.composition
requires:
  - expertise.rust
peers:
  - expertise.zip
  - subsystem.core-data
  - crosscut.data-integrity
  - crosscut.trust-boundaries
composes:
libraries:
  - sevenz-rust2
artifacts:
load_when:
  - "sevenz-rust2, sevenz-rust2 crate, sevenz-rust2 archive, sevenz, 7zip, 7-zip, solid block, lzma2, .7z"
  - "*.7z, crates/rf-archive/src/*"
est_tokens: 260
---

# sevenz-rust2 — when this expertise is in play

## In play for

Creating and editing 7z archives, and reading those the project's own engine hands over.

## What goes wrong without it

- A reading bug is chased here although the own engine, tried first, handled the archive.
- Protections of newer releases are assumed: they are not in this pin, so the caller has to bound output.
- An archive with a compression method outside the enabled features is reported as damaged.
- The older crate with a similar name, which has open advisories, is used instead.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/sevenz-rust2.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/sevenz-rust2.md`. There is no best-practices page.
