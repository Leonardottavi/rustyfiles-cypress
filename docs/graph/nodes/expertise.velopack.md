---
id: expertise.velopack
tier: 2
kind: expertise
origin: project
title: velopack — when Velopack expertise is in play, and what it composes
owns:
  - velopack.applicability
  - velopack.composition
requires:
  - expertise.rust
peers:
  - expertise.ureq
  - expertise.github-actions
  - subsystem.app-features
  - subsystem.build-release
composes:
libraries:
  - velopack
artifacts:
load_when:
  - "velopack, velopack crate, velopack update, vpk pack, update check, update download, apply an update, delta update, release feed"
  - "install hook, uninstall hook, update hook, execution stub"
  - "vendor/velopack/*, **/installer.rs, **/updates.rs, **/vpk-sign.ps1"
est_tokens: 340
---

# velopack — when this expertise is in play

## In play for

The install and update path: hooks at start-up, the update check and download, applying at restart
(`crates/rf-app/src/installer.rs`, `crates/rf-mac/src/updates.rs`), the vendored crate, and the packing
steps of the release workflow.

## What goes wrong without it

- The crate, the vendored copy and the `vpk` tool move apart, and the packed update no longer matches the client.
- Code placed before the start-up hooks runs in an install or uninstall, or the hooks never run.
- A side process, or one inside an MSIX package, applies an update and ends or deletes the user's install.
- Replacing the vendored folder drops the local changes, among them trust in the system certificate store.
- A `vpk` change silently ships the stock stub that antivirus engines flag.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/velopack.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/velopack.md`. There is no best-practices page.
