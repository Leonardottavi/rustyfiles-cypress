# Library: russh and russh-sftp

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 0.66 | 0.66.1 | `crates/rf-win`, `crates/rf-linux` | SSH client |
| 4 | 4.0.0 | same crates, `russh-sftp` | SFTP client on top of russh |

- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/Eugeny/russh and https://github.com/AspectUnk/russh-sftp
- **Manifest line:** `crates/rf-win/Cargo.toml:50-51`, `crates/rf-linux/Cargo.toml:31-32` (no default features; `ring`, AES-CTR and GCM, ECDH and ML-KEM exchange, ECDSA and RSA keys, key encryption, `hash-sha1`)
- **License:** not recorded
- **Maintenance signal:** russh 0.66.2 is newer (15 December 2026); russh-sftp 4.0.0 dates from 2026-11-21
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

SFTP browsing and transfer in `crates/rf-win/src/sftp.rs`. `rf-linux` compiles the same file by `#[path]`, so an edit reaches both
platforms, and both manifests must carry the same features.

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-win`.

## 3. Used API surface

```
client::{connect, Config, Handler, Handle, AuthResult}; Handler::check_server_key
Handle::authenticate_none/_password/_publickey/_publickey_with, best_supported_rsa_hash, channel_open_session, is_closed
keys::known_hosts::{check_known_hosts_path, known_host_keys_path, learn_known_hosts_path}; keys::load_secret_key
keys::agent::client::AgentClient::{connect_named_pipe, connect_env}
russh_sftp::client::SftpSession   # new, set_timeout, read_dir, metadata, open, create, rename, posix_rename, canonicalize, create_dir
```

## 4. Project idioms

- Host key: known connects; unknown stops and asks; changed, or a known host offering another key type, is refused. `trust` writes
  only the key whose fingerprint the user saw.
- Sign-in order: `none` (to learn the methods), agent keys, `~/.ssh` keys without a passphrase, then a password typed for that one
  connection. Passwords are never written.
- One runtime with one worker; 15 s to connect and sign in, 20 s per request (`CONNECT_FOR`, `ASK_FOR_SECS`).
- Only a listing is retried on a new connection. Work that changes the server is never tried twice.
- Uploads end with `shutdown().await`, because dropping a file hides write errors.
- Server names pass `safe_name` / `comes_down` before they become local paths; recursion stops at depth 64.

## 5. Pitfalls and sharp edges

- 2026-12-21, algorithms are features: since 0.66.0 only Ed25519, Curve25519 and ChaCha20-Poly1305 are built without extra
  features. Removing one from the list breaks older servers.
- 2026-12-21, dead peers: `inactivity_timeout` is `None` and no keep-alive is set, so a pooled connection to a vanished peer is noticed
  only by request timeouts (inference).
- 2026-12-21, large folders: `read_dir` collects every entry with no cap seen upstream (inference).
- 2026-12-21, rename: plain `rename` and `posix_rename` differ on overwrite. `move_into` checks for an existing name first.
- 2026-12-21, shared source: a new `crate::` dependency in `sftp.rs` breaks `rf-linux`.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** https://rustsec.org/packages/russh.html and the GitHub advisories. None found open for 0.66.1 on 2026-12-21.
- **Floor:** the pin is exactly the patched version for GHSA-x27v-4rm5-89m6 and GHSA-x28r-6p66-v6mv.
- `russh-sftp` has no advisories, no security policy and no RustSec page: absence of a report, not an audit.
- Certificate host keys: the handler takes `public_key()` and checks it against `known_hosts`; CA rules are not evaluated.
- **Watcher:** `cargo deny` in CI on pull requests.

## 8. Upgrade path

- **Next pin watched:** 0.66.2 (final `ssh-key` 0.7.0; its zlib fix does not apply, compression is not built).
- Changes from `russh-sftp` 3 to 4 are not recorded.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/russh-0.66.md](../sources/normalized/russh-0.66.md): https://docs.rs/russh/0.66.1/russh/, retrieved 2026-12-21
- [normalized/russh-sftp-4.0.md](../sources/normalized/russh-sftp-4.0.md): https://docs.rs/russh-sftp/4.0.0/russh_sftp/client/, retrieved 2026-12-21

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

`aws-lc-rs`, the default crypto backend, was avoided because it wants CMake and NASM (`crates/rf-win/Cargo.toml:49`).

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
