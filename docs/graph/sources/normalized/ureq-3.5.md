---
source-title: ureq 3.5.1 README, manifest, source, and upstream CHANGELOG
source-url: https://github.com/algesten/ureq/tree/3.5.1
source-maintainer: algesten and contributors
source-version-coverage: "3.5.1 (locked); CHANGELOG from main through the unreleased section"
retrieved: 2026-12-21
license: MIT OR Apache-2.0
raw: raw/ureq-readme-3.5.1-2026-12-21.md, raw/ureq-manifest-3.5.1-2026-12-21.txt, raw/ureq-src-config-3.5.1-2026-12-21.txt, raw/ureq-src-proxy-3.5.1-2026-12-21.txt, raw/ureq-src-body-3.5.1-2026-12-21.txt, raw/ureq-changelog-main-2026-12-21.md
reliability: official
---

# ureq 3.5.1

Blocking HTTP client. Locked at 3.5.1; the manifests say `~3.5`.

## Features
- Default: `rustls` (ring provider) and `gzip`. rf-app adds `socks-proxy` and
  `win-system-proxy`; the vendored velopack adds `platform-verifier`. Features are unified,
  so one build of ureq gets all of them.
- TLS backend never changes by feature flags alone; `native-tls` must be configured on the
  agent.

## Defaults worth knowing (source, `config.rs`)
- All timeouts are unset except `timeout_await_100` (1 s). A call can block forever:
  set `timeout_global`, or connect and receive phase limits, on every agent.
- `http_status_as_error` true (4xx/5xx become `Error::StatusCode`, the body is lost).
- `https_only` false. `max_redirects` 10, error when exceeded.
- `redirect_auth_headers` Never.
- Response headers capped at 64 KiB; 3 idle connections per host, 15 s idle age.
- `proxy` is taken from `Proxy::try_from_env()` for every default config, including the
  convenience functions.

## Body limits
- `read_to_string`, `read_to_vec`, `read_json` are capped at 10 MB.
- `with_config()` starts unlimited until `.limit(n)` is set. `as_reader` / `into_reader`
  are not the 10 MB path: a streaming download needs its own size cap.
- 3.5.2 lists "Apply response body limits after all decoding" (#1231), so at 3.5.1 do not
  count on a limit to bound decompressed gzip output.

## Agents
- Clones share the pool. Reuse one agent; a new agent per request means a new TLS
  handshake.
- `timeout_global` covers redirects and reading the body, including time between reads.

## TLS roots
- Default is bundled `webpki-roots`: not updated with the OS, ignores locally installed
  roots, no revocation. For OS trust use `RootCerts::PlatformVerifier` with the
  `platform-verifier` feature, configured per agent. The feature alone changes nothing.
  Upstream recommends it for many or untrusted servers.

## Proxies
- Environment order: `ALL_PROXY`, `HTTPS_PROXY`, `HTTP_PROXY` (and lowercase). `NO_PROXY`
  bypasses.
- With `win-system-proxy` (source, `proxy.rs`): if no environment proxy, read HKCU
  Internet Settings `ProxyEnable == 1` and `ProxyServer`, prefixed with `http://`. If no
  `NO_PROXY`, use `ProxyOverride` split on `;`, dropping `<local>`.
- Inferences from that code, not tested: PAC / auto-detect settings are not read; the
  per-protocol `ProxyServer` form (`http=..;https=..`) is not parsed specially.
- Credentials in a proxy URL are decoded once since 3.5.0; a literal `%` is `%25`.

## Logging
- `TRACE` dumps the wire unredacted. Never ship it enabled or ask users for such a log.
  `DEBUG` logs URIs (query strings are part of a URI) and an allow-list of headers.

## Stability
- Semver, except the `unversioned` module and rustls-specific hooks. MSRV 1.85 since 3.3.0.

## After the pin
- 3.5.2: the body-limit fix above, exact-limit bodies accepted, next address tried on
  NetworkDown. Inside `~3.5`, so a lock update takes it.
- 3.6.0: rustls defaults to `aws-lc-rs` (C build; the manifests exclude it for that
  reason), connection reuse and CONNECT deadline changes, `cookie` updated for
  RUSTSEC-2026-0594. That advisory concerns the cookie dependency; the `cookies` feature
  is not among the ones named in the manifests here.
- Unreleased: plain HTTP through an HTTP(S) proxy will be forwarded, not tunnelled.

## Advisories
OSV (crates.io, `ureq` and `ureq-proto`) returned none and the repository advisory list was
empty on 2026-12-21. Transitive crates were not checked here.
