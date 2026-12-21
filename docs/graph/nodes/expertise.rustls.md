---
id: expertise.rustls
tier: 2
kind: expertise
origin: project
title: rustls — when rustls expertise is in play, and what it composes
owns:
  - rustls.applicability
  - rustls.composition
requires:
  - expertise.rust
peers:
  - expertise.quinn
  - expertise.ureq
  - subsystem.core-data
  - crosscut.trust-boundaries
composes:
libraries:
  - rustls
artifacts:
load_when:
  - "rustls, rustls crate, certificate verifier, self-signed certificate, mutual tls, crypto provider, webpki"
  - "certificate fingerprint, pairing code, rcgen, aws-lc-rs, ring backend"
  - "**/tls.rs, **/identity.rs"
est_tokens: 270
---

# rustls — when this expertise is in play

## In play for

Ferry's certificates, verifiers and pairing code, and any choice of the crypto backend for the crates that
use rustls underneath.

## What goes wrong without it

- The permissive verifier is read as a bug and "fixed", or copied to a place where nothing checks the
  fingerprint afterwards. Here identity is decided above TLS.
- A signature check is stubbed out, and a peer no longer proves it holds its key.
- Default features bring in a second crypto backend and break the ARM64 build.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/rustls.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/rustls.md`. There is no best-practices page.
