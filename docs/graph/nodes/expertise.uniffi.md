---
id: expertise.uniffi
tier: 2
kind: expertise
origin: project
title: uniffi — when UniFFI expertise is in play, and what it composes
owns:
  - uniffi.applicability
  - uniffi.composition
requires:
  - expertise.rust
peers:
  - expertise.swift
  - subsystem.cross-platform
composes:
libraries:
  - uniffi
artifacts:
load_when:
  - "uniffi, uniffi crate, uniffi export, uniffi bindings, swift bindings, generated bindings, ffi bridge, foreign trait"
  - "ferrylistener"
  - "*rf-mac/*"
est_tokens: 440
---

# uniffi: when this expertise is in play

## In play for

The bridge between the Rust core and the Swift app: anything marked `uniffi::` in `crates/rf-mac/src/`,
and the binding step of `macos/build.sh`. A change to a public type in `rf-core`, `rf-archive` or
`rf-nearby` that `rf-mac` uses reaches it too.

## What goes wrong without it

- Bindings and library come from different builds. The generated Swift is git-ignored, so nothing in
  a diff shows it.
- A blocking exported call runs on the Mac's main thread.
- A large array crosses the bridge. The design keeps a listing in Rust and hands out one row at a time.
- A Rust panic in an exported function that does not return `Result` is a fatal crash of the app.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/uniffi.md` §0. It is pinned in `rf-mac`'s own lockfile, not the root one.

## Depth

Pin, API used, sharp edges → `libraries/uniffi.md`. There is no best-practices page.
