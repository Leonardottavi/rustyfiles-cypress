# Library: mdns-sd

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 0.13 | 0.13.11 | `crates/rf-nearby` | same in the `rf-mac` lockfile; the last 0.13 release |

- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/keepsimple1/mdns-sd
- **Manifest line:** `crates/rf-nearby/Cargo.toml:19` (`0.13`)
- **License:** Apache-2.0 OR MIT
- **Maintenance signal:** active upstream (0.23.1 on 2026-12-18); the 0.13 line gets no fixes
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

Finds other devices for Ferry: advertises and browses `_rustyfiles._udp.local.` in `crates/rf-nearby/src/discovery.rs`. Ferry is
off by default (`ferry_enabled: false`, `crates/rf-settings/src/lib.rs:2887`).

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-nearby`.

## 3. Used API surface

```
ServiceDaemon::new, browse, stop_browse, register, unregister, shutdown
ServiceInfo::new(..).enable_addr_auto(), get_fullname, get_property_val_str, get_addresses, get_port
ServiceEvent::{ServiceResolved, ServiceRemoved, SearchStopped}; Receiver
```

## 4. Project idioms

- An advertisement is updated by registering again. Unregistering first sent a goodbye that made peers drop the device at every
  refresh (comment on `advertise`).
- `browse_again` stops and restarts the browse to ask the network at once.
- TXT values are untrusted hints. Identity is proven later in the TLS handshake (see [rustls](rustls.md)).

## 5. Pitfalls and sharp edges

- 2026-12-21, panics reachable from the local network, no 0.13 fix: a truncated HINFO record (upstream PR 499, fixed in 0.21.2)
  and a label of 64 bytes or more (issue 483, fixed in 0.20.3) panic the daemon thread. Upstream source read, not reproduced; that
  the second is reachable at this pin is inferred.
- 2026-12-21, effect here: with unwinding, discovery stops until restart. The Windows and Linux release profile sets
  `panic = "abort"` (`Cargo.toml` `[profile.release]`), so the whole app would end instead (inference, not reproduced).
  `crates/rf-mac` sets no abort profile.
- 2026-12-21, loopback flag: set it on the querier on Windows and on the responder on Unix.
- 2026-12-21, property size: docs say an entry over 255 bytes is truncated; the device name goes into one.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** none exists. RustSec has no page for the crate and upstream publishes no advisories, so `cargo deny` stays
  silent about the two panics above. Read the upstream changelog instead.
- **Watcher:** none.

## 8. Upgrade path

- **Next pin watched:** 0.21.2 or later, for both panic fixes.
- **Breaking on the way:** `ServiceEvent` becomes non-exhaustive and addresses become scoped (0.14); `ServiceResolved` carries
  `ServiceData` (0.15); loopback interfaces on by default (0.17); point-to-point interfaces excluded (0.18).
- Changelog entries for 0.22 to 0.23.1 were not retrieved.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/mdns-sd-0.13.md](../sources/normalized/mdns-sd-0.13.md): https://docs.rs/mdns-sd/0.13.11/mdns_sd/, retrieved 2026-12-21

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
