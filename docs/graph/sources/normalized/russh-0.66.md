---
source-title: russh 0.66.1 docs, releases and advisories
source-url: https://docs.rs/russh/0.66.1/russh/
source-maintainer: Eugeny
source-version-coverage: "russh 0.66.1 (0.66.2 delta noted)"
retrieved: 2026-12-21
license: see source
raw: withheld — the fetch tool returns a model summary; no page was held to snapshot
reliability: official
---

# russh 0.66.1

Other URLs: docs.rs/russh/0.66.1 `client/trait.Handler.html`, `client/struct.Config.html`,
`keys/known_hosts/`; https://raw.githubusercontent.com/Eugeny/russh/v0.66.1/russh/src/client/mod.rs;
https://github.com/Eugeny/russh/releases; https://github.com/Eugeny/russh/security/advisories;
https://rustsec.org/packages/russh.html

## Client essentials
- `Handler::check_server_key(&mut self, &PublicKeyOrCertificate) -> Result<bool, Error>`. The default
  rejects every key. The library verifies the exchange signature; trust is the application's decision.
- For certificates the docs give no validation logic: CA, validity and principals are the handler's job.
- `known_hosts`: `check_known_hosts[_path]`, `known_host_keys[_path]`, `learn_known_hosts[_path]`.
- `Config::default()`: `window_size` 2 MiB, `maximum_packet_size` 32 KiB, `channel_buffer_size` 100,
  `inactivity_timeout` None, `keepalive_interval` None, `keepalive_max` 3, `nodelay` false.
  With these, a dead peer is not detected unless keepalive or a timeout is set (inference).

## 0.66.0 breaking changes
- Algorithms are feature-gated. With default features off plus `ring`/`aws-lc-rs` only Ed25519,
  Curve25519 and ChaCha20-Poly1305 are built; everything else needs its feature. Losing one breaks
  old servers.
- russh no longer enables Tokio's multi-thread runtime; the application must.
- `authenticate_openssh_cert` takes `PrivateKeyWithHashAlg`; `Names.cipher` split per direction.
- `Preferred::POST_QUANTUM` has no classical fallback.

## Releases after the pin
- 0.66.1 added `start_session`. 0.66.2 (15 Dec): ssh-key 0.7.0 final, `request_hostkeys_prove` public,
  and rejection of a zlib stream end inside a packet. The lockfile has no `flate2` dependency for
  russh, so compression is not built (the zlib fix therefore does not apply; inference).

## Advisories
None found that leaves 0.66.1 unpatched (GitHub list pages 1-2 and RustSec).

| ID | What | Patched |
|---|---|---|
| GHSA-x27v-4rm5-89m6 | host/user certificate type not checked, client and server | 0.66.0 |
| GHSA-x28r-6p66-v6mv | agent server lock | 0.66.0 |
| GHSA-66vf-xq4p-pg7q | host-key algorithm preference not enforced | 0.65.3 |
| GHSA-ppq4-8rhp-9xrq | client reply queue memory growth | 0.65.3 |
| GHSA-7qgr-cjxw-6vjf | unsolicited channel confirmations | 0.65.4 |
| GHSA-9264-jvgf-6w2f | `kex_done` ran before host key check | 0.65.1 |
| RUSTSEC-2026-0495 | agent confirm ignored | 0.65.0 |
| GHSA-fw5c-8223-6h42 | zero max packet size hangs writes | 0.65.0 |
| GHSA-3hm4-p7h4-rvwp | stack exhaustion, nested certificates (root in ssh-key) | russh 0.65 |
| RUSTSEC-2026-0492 | callbacks for never-opened channels | 0.63.1 |
| RUSTSEC-2026-0493 / -0494 | decompression bomb / oversized fields | 0.61.1 / 0.61.0 |
| RUSTSEC-2026-0154 / -0496 | agent frame / keyboard-interactive allocation | 0.60.3 / 0.60.1 |
| RUSTSEC-2024-0450 | packet length allocation | 0.44.1 |

The other entries on those list pages (Sep-Nov 2026, agent/pageant/config/server) were not opened
one by one; all predate 0.66.0, patched versions unconfirmed.
The pin is exactly at the floor for the two 0.66.0 fixes.
