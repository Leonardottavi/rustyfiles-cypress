---
source-title: quinn 0.11 API docs, releases and advisories
source-url: https://docs.rs/quinn/0.11.12/quinn/
source-maintainer: quinn-rs
source-version-coverage: "quinn 0.11.12, quinn-proto 0.11.19, quinn-udp 0.5.16"
retrieved: 2026-12-21
license: see source
raw: withheld — the fetch tool returns a model summary; no page was held to snapshot
reliability: official
---

# quinn 0.11.12 (quinn-proto 0.11.19, quinn-udp 0.5.16)

Other URLs: docs.rs/quinn/0.11.12 struct pages `TransportConfig`, `Connection`, `SendStream`,
`Incoming`, `Endpoint`; https://github.com/quinn-rs/quinn/releases;
https://github.com/quinn-rs/quinn/security/advisories; https://rustsec.org/packages/quinn-proto.html

## Streams and connection
- `open_bi` does not notify the peer until data is written. The opener must write before the peer's
  `accept_bi` can complete; waiting on the reply without writing never succeeds.
- Dropping the last `Connection` clone and stream object closes the connection (code 0, empty reason).
- `close` abandons pending data; reason is truncated to fit one packet. A sender only knows data
  reached the remote QUIC stack, not the application. `Endpoint::wait_idle` gives the close frame time.
- `wait_idle` does not close connections or refuse new ones; call `close` for that.
- `closed()` also resolves for routine outcomes (`LocallyClosed`, `ApplicationClosed`).
- `peer_identity` is `Option`; with rustls it downcasts to `Vec<CertificateDer>`.
- `export_keying_material`: both sides need the same label, context and output length.

## SendStream
- `write_all` is not cancel safe: a dropped future may have written part of the buffer.
- Drop without `reset` finishes the stream implicitly (so an abandoned transfer looks finished
  to the stream layer; `reset` to signal abort. The second clause is inference).
- `stopped()` yields `None` once all data is acknowledged; that is not proof the peer processed it.

## Endpoint and Incoming
- On Windows a wildcard IPv6 server socket cannot reach IPv4 by default; bind the family needed.
- `Incoming`: `accept`, `refuse`, `retry` (only if `may_retry`), `ignore`. Until
  `remote_address_validated()` is true the source address is unproven.

## TransportConfig
- `max_idle_timeout` default 30 s; effective value is the minimum of both peers. Disabling it can
  leave futures hung forever (upstream warns against it).
- `keep_alive_interval` default off; one side suffices; must be below both idle timeouts.
- Worst-case receive memory: `max_concurrent_bidi_streams * stream_receive_window`, bounded by
  `receive_window`. `send_window` caps retained written bytes; keep it low with many connections.
- Defaults are tuned for 100 Mbps at 100 ms RTT.

## Advisories
None found that leaves the pinned versions unpatched.

| ID | What | Patched |
|---|---|---|
| RUSTSEC-2026-0523 | MAX_STREAM_DATA opens streams past the limit (`accept_bi` loop exhausts memory) | proto >=0.11.19 |
| RUSTSEC-2026-0524 | long Retry token panics or OOMs a client | proto >=0.11.19 |
| RUSTSEC-2026-0343 | datagram accounting panic (only 0.11.17) | proto >=0.11.18 |
| RUSTSEC-2026-0338 | zero-length STREAM panic, unordered reads | proto >=0.11.18 |
| RUSTSEC-2026-0340 | ACK delay panic (only with ACK_FREQUENCY on) | proto >=0.11.18 |
| RUSTSEC-2026-0339, -0341, -0342 | retired CID, reassembly, zero-length datagram memory growth | proto >=0.11.17 |
| RUSTSEC-2026-0185 | reassembly memory exhaustion | proto >=0.11.15 |
| RUSTSEC-2026-0037 | endpoint DoS | proto >=0.11.14 |
| GHSA-6pp4-4cxf-xf88 | `recv_single` spin (Unix fallback path only) | udp >=0.5.16 |

The pins are exactly at the floor for -0523, -0524 and the quinn-udp fix: any downgrade reopens them.
RUSTSEC-2024-0373 and -2023-0063 were listed but not opened.
