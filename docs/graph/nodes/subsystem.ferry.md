---
id: subsystem.ferry
tier: 2
kind: subsystem
title: ferry — rf-nearby, sending files to nearby devices
repo: crates/rf-nearby
owns:
  - ferry.menu
  - ferry.flow
  - ferry.admission-rules
requires:
peers:
  - crosscut.trust-boundaries
  - crosscut.data-integrity
  - subsystem.app-features
  - subsystem.cross-platform
  - expertise.quinn
  - expertise.rustls
  - expertise.mdns-sd
libraries:
  - quinn
  - rustls
  - mdns-sd
artifacts:
  - api/nearby-protocol.md
load_when:
  - "rf-nearby"
  - "Ferry, Ferry transfer, Ferry connection, Ferry protocol, send files with Ferry, Ferry in the app"
  - "nearby transfer, nearby device, nearby devices, send to a computer, transfer between devices"
  - "pairing code, pair a device, trusted devices, device identity"
est_tokens: 800
---

# ferry

## What this is

Ferry finds devices on the local network, pairs them and sends files between them. The engine is
`crates/rf-nearby`; the Windows and Linux screens are in `crates/rf-app/src/ferry.rs`, and the macOS app
uses the same engine through `rf-mac`. A change to what is sent reaches every platform and older copies.

## What you must know

**Flow.** `Nearby::start` (`src/lib.rs:189`) owns a small tokio runtime, the QUIC endpoint, the accept
loop and mDNS. Then: `discovery.rs` finds peers → `transfer.rs` opens a connection and says hello →
`incoming` (`:265`) → `receive` (`:305`) decides, stages and checks. Callbacks arrive on the crate's own
threads.

**Who gets in.**
- Ferry is off by default (`crates/rf-settings/src/lib.rs:2885`).
- TLS accepts any self-signed certificate and proves only that the peer holds its key (`tls.rs` header).
  Identity is decided above it, by the certificate's fingerprint or by the user. This is by design.
- What mDNS says about a device is a claim. The id in the hello must match the certificate.
- Pairing shows the same six digits on both sides, and both users confirm.
- Limits before trust: 16 connections waiting for a hello, 4 offers waiting for the user, one per device
  (`lib.rs:27,37`).

**What arrives.** Paths pass `safe_parts` (`proto.rs:126`), the check for every platform; `local_name`
rewrites names on Windows only. An item keeps the ending `.ferrying` until its BLAKE3 hash matches, so a
broken transfer leaves nothing that looks finished.

## Sharp edges

From static reading on 2026-12-21, not reproduced.

- Clients compare the refusal texts, so their wording must not change (`api/nearby-protocol.md`).
- The engine listens on IPv4 only (`0.0.0.0`), while discovery can return IPv6 addresses.
- One unreadable entry fails the whole offer (`transfer.rs:30` `collect`).
- Error texts here are English and do not pass through the translator.
- The discovery library has known panics that a local device can trigger; see `libraries/mdns-sd.md`.
- A damaged trust list or identity file loses all pairings: `crosscut.data-integrity`.

## Where the code is

`crates/rf-nearby/src/{lib,discovery,identity,proto,tls,transfer,trust}.rs`; loopback tests in
`crates/rf-nearby/tests/loopback.rs`, which use `Config { local_only, discovery: false }`.

## Leaves

- `api/nearby-protocol.md`: load when a message, constant, limit or refusal of the protocol changes.

## Neighbours

- `crosscut.trust-boundaries`: before changing admission, pairing or limits.
- `crosscut.data-integrity`: the trust and identity files, and the staging rule.
- `subsystem.app-features`: the caller in the app.
- `subsystem.cross-platform`: the Mac bridge when a public type changes.
- `expertise.quinn`, `expertise.rustls`, `expertise.mdns-sd`: transport, certificates, discovery.
