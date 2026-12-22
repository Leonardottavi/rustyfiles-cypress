---
source-title: mdns-sd 0.13.11 docs, parser source, changelog and panic issues
source-url: https://docs.rs/mdns-sd/0.13.11/mdns_sd/
source-maintainer: keepsimple1
source-version-coverage: "0.13.11 (2025-07-08); fixes tracked up to 0.23.1 (2026-12-18)"
retrieved: 2026-12-21
license: Apache-2.0 OR MIT
raw: withheld — the fetch tool returns a model summary; no page was held to snapshot
reliability: official
---

# mdns-sd 0.13.11

Other URLs: https://docs.rs/mdns-sd/0.13.11/src/mdns_sd/dns_parser.rs.html;
https://github.com/keepsimple1/mdns-sd/blob/main/CHANGELOG.md; issues 483, 406; PRs 484, 499;
https://docs.rs/crate/mdns-sd/0.13.11

## WARNING: LAN-reachable daemon-thread panics with no 0.13 fix
No newer 0.13.x exists (next release is 0.14.0). No CVE, RUSTSEC or GHSA entry was found for the
crate (RustSec has no package page; upstream publishes no advisories and has no SECURITY.md), so
`cargo audit` will not report these.

1. Truncated HINFO record: 0.13.11 `read_char_string` indexes `self.data[self.offset]` with no bounds
   check, and `read_rr_records` calls it for HINFO (read in the 0.13.11 source). PR 499 states 23
   bytes from any host on the link kill the daemon thread. Fixed in 0.21.2.
2. Label of 64+ bytes in a re-encoded name: issue 483 (reported on 0.20.2) panics on the assert in
   `write_utf8`; 0.13.11 has `assert!(utf.len() < 64)`. Fixed by PR 484 (0.20.3). That 0.13.11 is
   reachable the same way is inferred, not reproduced.

After such a panic discovery stops for the rest of the process lifetime (issue 483).

## API used at this version
- `ServiceDaemon` is a cloneable handle to a daemon thread; fixed port 5353.
- `browse(ty)` needs `._tcp.local.` or `._udp.local.`; `register` again (no unregister) to update.
- `stop_browse`, `unregister`, `shutdown`, `status`: retry only on `Error::Again`; any other
  `status` error means the daemon is stopped.
- `ServiceInfo::new(ty_domain, my_name, host_name, ip, port, properties)`. Instances sharing a host
  name resolve to the same addresses. A property entry is limited to 255 bytes (docs say longer is
  truncated; 0.19.1 later turned oversize into an error).
- `enable_addr_auto` tracks host address changes. `set_requires_probe(false)` only if conflicts
  are impossible.
- `disable_interface`/`enable_interface` select interfaces. Multicast loopback is on by default;
  set it on the querier on Windows, on the responder on Unix.
- `verify` flushes records on timeout and may emit `ServiceRemoved`.
- Records and names from the network are untrusted (inference from the above).

## Cost of upgrading (changelog)
- 0.14: `ServiceEvent` non_exhaustive, scoped IPs. 0.15: `ServiceData` merged into `ServiceResolved`.
- 0.17: loopback interfaces on by default. 0.18: `reuseport` feature removed, point-to-point
  interfaces excluded by default.
- 0.21: outgoing packets capped at 1452 bytes. 0.21.5: monotonic timers, sleep counts toward TTL.
  0.21.6: fixes daemon deadlock under event backpressure.
- 0.22 to 0.23.1 changelog entries were not retrieved.
