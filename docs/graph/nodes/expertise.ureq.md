---
id: expertise.ureq
tier: 2
kind: expertise
origin: project
title: ureq — when ureq expertise is in play, and what it composes
owns:
  - ureq.applicability
  - ureq.composition
requires:
  - expertise.rust
peers:
  - expertise.velopack
  - expertise.rustls
  - subsystem.app-features
composes:
libraries:
  - ureq
artifacts:
load_when:
  - "ureq, ureq crate, ureq agent, http request, http client, http call, https, behind a proxy, system proxy, socks proxy"
  - "resume a download, root certificates, certificate store"
  - "**/addons.rs, **/stream.rs"
est_tokens: 300
---

# ureq — when this expertise is in play

## In play for

Any HTTP request made from Rust: the add-on and theme stores, release notes, short links, the
HyperDownload RPC, the local media stream, and Velopack's downloads underneath.

## What goes wrong without it

- A new agent without limits blocks its thread forever: the client sets no timeouts of its own.
- A new agent built outside the shared helper loses the Windows proxy and the system certificates, so it
  fails on company networks where the store works.
- A minor bump pulls in a C crypto library that the ARM64 build cannot assume.
- A streamed body is read without a cap.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/ureq.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/ureq.md`. There is no best-practices page.
