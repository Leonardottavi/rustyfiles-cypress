# Library: ureq

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 3 | 3.5.1 | workspace: `crates/rf-app`, `crates/rf-player`, `vendor/velopack` | held below 3.6 on purpose |
| 3 | 3.5.2 | `crates/rf-mac` lockfile, through velopack | its own lockfile; see section 5 |

- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/algesten/ureq
- **Manifest line:** `crates/rf-app/Cargo.toml:20` (`~3.5`, `socks-proxy`, `win-system-proxy`); `crates/rf-player/Cargo.toml:19` (`~3.5`, no default features); `vendor/velopack/Cargo.toml` (`3.4`, `platform-verifier`)
- **License:** MIT OR Apache-2.0
- **Maintenance signal:** 3.5.2 and 3.6.0 are newer; dates not recorded
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

Blocking HTTP client for the add-on and theme stores, GitHub release notes, short links, the HyperDownload RPC, Velopack's
downloads, and the local stream of a file being downloaded (`crates/rf-player/src/stream.rs`). Weather uses WinHTTP and FTP uses
WinINet instead.

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-app`.

## 3. Used API surface

```
Agent::config_builder().timeout_connect/timeout_recv_body/timeout_global/http_status_as_error/tls_config/proxy
tls::TlsConfig, tls::RootCerts::PlatformVerifier, Proxy::try_from_env, Proxy::new, http::Uri
Body::into_reader   # always read through a caller-side cap or an exact range length
```

## 4. Project idioms

- `agent()` / `agent_with()` in `crates/rf-app/src/addons.rs` is the configured client: 15 s connect, 60 s body, platform
  certificates, environment proxy first, then the Windows proxy.
- `proxy_url` in the same file parses the per-protocol `ProxyServer` form, which ureq's own code does not treat specially.
- `read_source_max` caps a list with `take(max + 1)`. `download` resumes with `Range` and gives up after repeated empty tries.
- `http_status_as_error(false)` everywhere, with an explicit status check.

## 5. Pitfalls and sharp edges

- 2026-12-21, no default timeouts: every agent must set them, or a call can block forever. All non-test agents read here do,
  except the vendored Velopack agent (see [velopack](velopack.md)).
- 2026-12-21, agents outside the shared helper: `installer.rs:208` `learn_importance`, `bench_view.rs:418` and `hyperdownload.rs:242`
  build their own from ureq's defaults. The default reads the environment proxy and, with `win-system-proxy`
  (`crates/rf-app/Cargo.toml:20`), the Windows proxy. It trusts only the bundled roots and does not parse the per-protocol
  `ProxyServer` form (`http=..;https=..`), so these agents can fail where the store works (inference; the third calls only
  `127.0.0.1`).
- 2026-12-21, body limits: `into_reader` has no 10 MB cap, and at 3.5.1 a limit may not bound decompressed gzip output (fixed in
  3.5.2).
- 2026-12-21, download size: the add-on `download` loop stops at the listed size only between requests; no hard cap was seen.
- 2026-12-21, rf-mac: only the vendored requirement `3.4` applies there, so a lock update could select 3.6 and its `aws-lc-rs`
  default. The `~3.5` hold does not protect that lockfile (inference from the manifests).
- 2026-12-21, proxy gaps: PAC and auto-detect settings are not read (inference from upstream source).

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** OSV and the repository list; none for `ureq` or `ureq-proto` on 2026-12-21. Transitive crates not checked.
- `TRACE` logging dumps the wire unredacted; `DEBUG` logs URIs with query strings. Never ask a user for such a log.
- Add-on file URLs may be `http://` (`addons.rs`); integrity then rests on the catalogue's SHA-256.
- **Watcher:** `cargo deny` in CI on pull requests, root lockfile only (inference).

## 8. Upgrade path

- **3.5.2** is inside `~3.5` and brings the body-limit fix.
- **3.6.0** makes rustls default to `aws-lc-rs`, a C build the ARM64 build cannot assume (comment at
  `crates/rf-app/Cargo.toml:19`).

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/ureq-3.5.md](../sources/normalized/ureq-3.5.md): https://github.com/algesten/ureq/tree/3.5.1, retrieved 2026-12-21

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
