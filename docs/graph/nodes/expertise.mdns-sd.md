---
id: expertise.mdns-sd
tier: 2
kind: expertise
origin: project
title: mdns-sd — when mdns-sd expertise is in play, and what it composes
owns:
  - mdns-sd.applicability
  - mdns-sd.composition
requires:
  - expertise.rust
peers:
  - expertise.quinn
  - subsystem.core-data
  - crosscut.trust-boundaries
composes:
libraries:
  - mdns-sd
artifacts:
load_when:
  - "mdns-sd, mdns-sd crate, mdns daemon, mdns, dns-sd, bonjour, zeroconf, service discovery, device discovery, service daemon"
  - "find devices, nearby devices"
  - "**/discovery.rs"
est_tokens: 270
---

# mdns-sd — when this expertise is in play

## In play for

How Ferry finds and announces devices on the local network (`crates/rf-nearby/src/discovery.rs`).

## What goes wrong without it

- The advisory tools are trusted: they stay silent about known panics that a host on the local network can
  trigger at this pin.
- An advertisement is unregistered and registered again, and the other devices drop this one from their lists.
- What a record claims (name, id, visibility) is treated as proven.
- The upgrade is taken as a routine bump; several releases on the way change events and interfaces.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/mdns-sd.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/mdns-sd.md`. There is no best-practices page.
