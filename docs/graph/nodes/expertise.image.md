---
id: expertise.image
tier: 2
kind: expertise
origin: project
title: image — when the image crate expertise is in play, and what it composes
owns:
  - image.applicability
  - image.composition
requires:
  - expertise.rust
peers:
  - expertise.filmcraft
  - subsystem.media
  - subsystem.windows-integration
  - crosscut.trust-boundaries
composes:
libraries:
  - image
artifacts:
load_when:
  - "image crate, imagereader, image decoder, dynamicimage, decode a picture, picture decoder, exif orientation"
  - "animated gif, apng, webp, avif"
  - "**/look/decode.rs, **/picture*.rs"
est_tokens: 270
---

# image — when this expertise is in play

## In play for

Any code that decodes or writes a picture: previews, thumbnails, icons, theme assets, store screenshots and
the converter.

## What goes wrong without it

- A decoder is built directly and runs without memory limits; only the reader type starts with them.
- A decoder panic is expected to be caught. The release build aborts instead.
- An animation is bounded per frame but not in total.
- Pictures come out sideways, because decoding does not apply the stored orientation.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/image.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/image.md`. There is no best-practices page.
