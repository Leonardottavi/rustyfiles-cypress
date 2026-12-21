---
id: expertise.filmcraft
tier: 2
kind: expertise
origin: project
title: filmcraft — when FilmCraft expertise is in play, and what it composes
owns:
  - filmcraft.applicability
  - filmcraft.composition
requires:
  - expertise.rust
peers:
  - expertise.image
  - subsystem.media
  - crosscut.trust-boundaries
composes:
libraries:
  - filmcraft
artifacts:
load_when:
  - "filmcraft, filmcraft crate, filmcraft decoder, media decoder, software decoder, preview player, opus decoder"
  - "crates/rf-player/src/*.rs"
est_tokens: 260
---

# filmcraft — when this expertise is in play

## In play for

The preview player's decoding in `crates/rf-player`, and Opus input of the converter.

## What goes wrong without it

- Frame times from the library are used as they come; most sources report zero.
- A large file is opened through the whole-file path and read into memory.
- A closed preview keeps reading a file on a slow share.
- A hostile file is assumed to fail cleanly. Upstream states no limits, and the decoding runs inside the app.
- Only some of the six pinned revisions are moved.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/filmcraft.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/filmcraft.md`. There is no best-practices page.
