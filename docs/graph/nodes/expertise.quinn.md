---
id: expertise.quinn
tier: 2
kind: expertise
origin: project
title: quinn — when quinn expertise is in play, and what it composes
owns:
  - quinn.applicability
  - quinn.composition
requires:
  - expertise.rust
peers:
  - expertise.rustls
  - expertise.mdns-sd
  - subsystem.core-data
  - crosscut.trust-boundaries
composes:
libraries:
  - quinn
artifacts:
load_when:
  - "quinn, quinn crate, quic, quic stream, quic transport, flow control"
  - "ferry transfer, ferry connection, nearby transfer"
  - "**/transfer.rs, **/proto.rs, **/tls.rs"
est_tokens: 270
---

# quinn — when this expertise is in play

## In play for

Ferry's connections and streams in `crates/rf-nearby`: opening, accepting, framing, sending files and
closing. The macOS app speaks the same protocol, so a wire change reaches both.

## What goes wrong without it

- The side that opens a stream waits before writing, and both peers wait forever.
- A finished stream is taken for a complete file. A dropped sender finishes its stream too.
- Limits before trust are loosened, and a stranger on the network can hold connections and memory.
- A lockfile downgrade reopens remote denial-of-service advisories.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/quinn.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/quinn.md`. There is no best-practices page.
