# Ferry protocol

Owner: `subsystem.core-data`. The project's own specification is
`docs/nearby-protocol.md`: it describes every message and is the contract
between the Windows and macOS apps. This page gives the constants and the
compatibility rules. Source and specification agreed on every point sampled on
2026-12-21; the rest was not compared, and nothing was run.

## Constants (paths under `crates/rf-nearby/src`)

| Item | Value | Source |
|---|---|---|
| protocol number | 1 | `proto.rs:7` |
| discovery | DNS-SD `_rustyfiles._udp.local.`, TXT `id`, `name`, `os`, `proto`, `vis`, `link` | `discovery.rs:13,56` |
| transport | QUIC, TLS 1.3, both sides present a self-signed certificate | `tls.rs:79,90` |
| ALPN | `rustyfiles-nearby/1` | `tls.rs:16` |
| control frame | u32 big-endian length, then JSON, at most 64 MiB | `proto.rs:9,106` |
| purposes | `send`, `pair`, `speed` | `proto.rs` |
| device id | first 20 hex digits of the certificate's SHA-256 | `identity.rs` |
| pairing code | 6 digits from the TLS exporter label `rustyfiles nearby pairing` | `tls.rs:111` |
| file check | BLAKE3 of every file before the final rename | `transfer.rs:183,681` |
| limits | 16 connections before hello, 4 waiting offers, 1 per device | `lib.rs:27,37` |

## Compatibility rules

- A device with another protocol number is ignored in discovery and its
  connection is closed.
- The refusal reasons are matched word for word by clients: do not reword them
  (last paragraph of the specification; `transfer.rs:305,789`).
- The hello's id must match the certificate; an id is never trusted alone.
- A change here needs `docs/nearby-protocol.md`, the macOS bridge
  (`crates/rf-mac/src/ferry.rs`) and older versions in the field considered
  together.

## Who may send

Visibility is off, trusted devices only, or everyone. Trusted devices can be
taken without asking when the app allows it; an unknown device is asked about
only under "everyone", and refused otherwise. The table is in the specification,
"Who is asked what".

Library pages: `libraries/quinn.md`, `libraries/rustls.md`,
`libraries/mdns-sd.md` (its open robustness issue is recorded there). Stored
identity and trust: `data/local-state-files.md`.
