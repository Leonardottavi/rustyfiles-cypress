# Library: rustls

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 0.23 | 0.23.49 | workspace: `crates/rf-nearby` direct; `ureq` and `quinn` transitively | `rustls-webpki` 0.103.17 |
| 0.23 | 0.23.46 | `crates/rf-mac` lockfile | `rustls-webpki` 0.103.17 |

- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/rustls/rustls
- **Manifest line:** `crates/rf-nearby/Cargo.toml:17` (`0.23`, no default features, `ring`, `std`, `logging`)
- **License:** not recorded
- **Maintenance signal:** not recorded
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

TLS under Ferry's QUIC. Direct use is `crates/rf-nearby/src/tls.rs` and `identity.rs`: TLS 1.3 only, mutual self-signed
certificates, identity decided by fingerprint above TLS. HTTPS elsewhere reaches rustls through [ureq](ureq.md).

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-nearby`.

## 3. Used API surface

```
ServerConfig / ClientConfig ::builder_with_provider(ring).with_protocol_versions(&[&version::TLS13])
client::danger::ServerCertVerifier, server::danger::ClientCertVerifier   # AnyCert in tls.rs
crypto::ring::default_provider, crypto::verify_tls13_signature
pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime}
```

## 4. Project idioms

- `AnyCert` accepts any certificate but really verifies the TLS 1.3 handshake signature, so the peer proves it holds the key.
  TLS 1.2 signatures always fail.
- Client authentication is mandatory; ALPN is `rustyfiles-nearby/1`.
- The caller must compare `peer_fingerprint` with the trusted device or ask the user. `pairing_code` comes from the TLS exporter,
  so a device in the middle cannot make both screens agree.
- The provider is passed explicitly; no process default is installed here.

## 5. Pitfalls and sharp edges

- 2026-12-21, no identity in TLS: any new code path that opens a connection must do the fingerprint check itself; TLS success says
  nothing about who the peer is.
- 2026-12-21, ring only: default features would add `aws_lc_rs`. The ARM64 build cannot assume CMake and NASM
  (`crates/rf-win/Cargo.toml:49`); `ring` itself needs clang there.
- 2026-12-21, feature union: another crate can enable `tls12`; the version list in the builder is what forbids it.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** https://rustsec.org/packages/rustls.html and https://rustsec.org/packages/rustls-webpki.html. None open for
  either lockfile's versions on 2026-12-21.
- **Floor:** 0.23.46 in `rf-mac` is exactly the patched version for RUSTSEC-2026-0346 to -0349. Do not go below it.
- Never log client session values with `Debug` (RUSTSEC-2026-0346, patched here).
- **Watcher:** `cargo deny` in CI on pull requests (root lockfile only, inference).

## 8. Upgrade path

Not recorded for this pin.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/rustls-0.23.md](../sources/normalized/rustls-0.23.md): https://docs.rs/rustls/0.23.49/rustls/, retrieved 2026-12-21

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
