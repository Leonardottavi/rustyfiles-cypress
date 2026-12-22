# Library: quinn

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 0.11 | 0.11.12 | `crates/rf-nearby` | with `quinn-proto` 0.11.19 and `quinn-udp` 0.5.16, same in the `rf-mac` lockfile |

- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/quinn-rs/quinn
- **Manifest line:** `crates/rf-nearby/Cargo.toml:16` (`0.11`, no default features, `runtime-tokio`, `rustls-ring`, `log`)
- **License:** not recorded
- **Maintenance signal:** not recorded
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

QUIC transport for Ferry, the LAN file transfer in `crates/rf-nearby`, used on Windows, Linux and macOS. The wire contract is
`docs/nearby-protocol.md`; certificates and verifiers are on the [rustls](rustls.md) page. `rcgen` makes the self-signed
certificate, `ring` hashes it, `blake3` checks each file.

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-nearby`.

## 3. Used API surface

```
Endpoint::server, accept, connect_with, close   # lib.rs start, transfer.rs connect
Connection::open_bi/accept_bi (control), open_uni/accept_uni (files), peer_identity, export_keying_material, close, closed
SendStream::write_all/finish; RecvStream::read_chunk; Incoming::refuse
TransportConfig, ServerConfig::with_crypto, ClientConfig::new, crypto::rustls::{QuicServerConfig, QuicClientConfig}   # tls.rs
```

## 4. Project idioms

- The opener writes its hello right after `open_bi`, which `accept_bi` on the other side needs.
- `transport()` in `tls.rs` sets every limit: 16 MiB per stream, 64 MiB per connection each way, 64 one-way streams, 5 s
  keep-alive, 30 s idle.
- Admission before trust: `MAX_BEFORE_HELLO` (16) connections, 10 s for the stream, 30 s for the hello (`lib.rs`, `transfer.rs`).
- A peer is accepted only if its hello id matches the certificate fingerprint; the sender checks the same.
- Before `close`, the receiver finishes its stream and waits up to 2 s for `closed()`.

## 5. Pitfalls and sharp edges

- 2026-12-21, end of stream is not success: dropping a `SendStream` finishes it. The project relies on the control-stream outcome
  and the BLAKE3 hash, not on stream end; keep it so.
- 2026-12-21, cancel safety: `write_all` may have written part of the buffer when its future is dropped.
- 2026-12-21, IPv4 only: the endpoint binds `0.0.0.0` (`lib.rs:198`), while mDNS may return IPv6 addresses. Whether IPv6 peers are
  meant to work is not recorded.
- 2026-12-21, frame size: control frames may be up to 64 MiB, the hello included, which arrives before trust. `read_frame` in
  `proto.rs` grows its buffer only with what arrives; keep that when changing it.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** https://rustsec.org/packages/quinn-proto.html and the repository's advisories. None open for the pins on 2026-12-21.
- **Floor:** the pins are the lowest patched versions for RUSTSEC-2026-0523 and RUSTSEC-2026-0524 (`quinn-proto`) and
  GHSA-6pp4-4cxf-xf88 (`quinn-udp`). Any downgrade reopens them. Older patched entries are listed in the normalized source.
- `RUSTSEC-2024-0373` and `RUSTSEC-2023-0063` were listed upstream but not opened.
- **Watcher:** `cargo deny` in CI on pull requests (root lockfile).

## 8. Upgrade path

Not recorded for this pin.

## 9. Performance & cost notes

Windows are sized to fill a gigabit link, per the comment on `transport()`; no measurement recorded.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/quinn-0.11.md](../sources/normalized/quinn-0.11.md): https://docs.rs/quinn/0.11.12/quinn/, retrieved 2026-12-21

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
