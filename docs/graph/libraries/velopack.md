# Library: velopack

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 1 | 1.2.161 | `crates/rf-app` (Windows), `crates/rf-mac` | vendored in `vendor/velopack`; the `vpk` tool in `release.yml` is pinned to the same version |

- **Ecosystem:** Cargo, by path
- **Registry / source:** https://github.com/velopack/velopack
- **Manifest line:** `crates/rf-app/Cargo.toml:59` (`=1.2.161`, feature `public-utils`); `Cargo.toml` `[patch.crates-io]`; `crates/rf-mac/Cargo.toml:35` (path)
- **License:** MIT
- **Maintenance signal:** 1.2.161 released 2026-09-29; a newer pre-release (1.3.39) dates from 2026-10-17
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

Install hooks, update check, download (full or delta), and restart into the new version, from the GitHub releases of the
project. Windows entry: `crates/rf-app/src/installer.rs`. macOS entry: `crates/rf-mac/src/updates.rs`. Packing and signing
happen in `.github/workflows/release.yml`; the hardening stance is in
[best-practices/github-actions.md](../best-practices/github-actions.md).

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-app`.

## 3. Used API surface

```
VelopackApp::build().set_auto_apply_on_startup(..).on_*_fast_callback(..).run()   # installer.rs startup; updates.rs updates_startup
UpdateManager::new(source, None, None)   # check_for_updates, download_updates, get_update_pending_restart, get_current_version_as_string
UpdateManager::wait_exit_then_apply_updates   # updates.rs
sources::GithubSource::new(repo, None, prerelease); trait UpdateSource   # wrapped by ChannelSource in installer.rs
PROGRESS_PREPARING (-1)   # local addition
```

## 4. Project idioms

- `startup()` runs before the rest of the app, because Velopack's hooks run and exit there.
- Only a start the user means as "open rustyfiles" applies a waiting update: `applies_update_at_start` refuses side processes
  (`--...` arguments), a process inside an MSIX package, and a version the user put off.
- `ChannelSource` narrows the feed to the user's channel, since the stock source only knows "pre-release or not".
- `deltas_are_the_smaller_download` drops the delta chain when the full package is smaller, on Windows and macOS.
- `within(CHECK_TIMEOUT, ..)` (20 s) bounds the Windows check from outside, because the update source sets no timeout.
- Local changes to the crate are listed in `vendor/velopack/VENDORED.md`; the shared download agent (issue 3752,
  `src/download.rs` `get_download_agent`) is also local and is not listed there.

## 5. Pitfalls and sharp edges

- 2026-12-21, version pair: moving the crate means moving `vendor/velopack`, the `=` pin and the `vpk` version together.
- 2026-12-21, stub replacement: `--signTemplate` is used to swap Velopack's stub for `rf-launcher` (`scripts/vpk-sign.ps1`). It
  depends on `vpk` calling the template for the stub; re-check on any `vpk` bump. The release fails if the stub ships.
- 2026-12-21, release window: the GitHub source reads the 10 newest releases and drops pre-releases afterwards. Ten newer betas
  could hide a stable release (inference, not reproduced).
- 2026-12-21, macOS check: `update_check` in `updates.rs` has no outer time limit like the Windows one, and the download agent sets
  none (static reading, not reproduced).
- 2026-12-21, install folder: `current\` is replaced whole at each update; keep no settings or logs there.
- 2026-12-21, hooks: no UI in a hook; install and uninstall hooks are killed after 30 s, updated and obsolete after 15 s.
- 2026-12-21, vendor tests: `vendor/velopack` is outside the workspace, so `cargo test --workspace` does not run its tests.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** OSV and the repository's advisory list; none on 2026-12-21.
- **Integrity:** packages are checked against the feed's SHA-256 (SHA-1 when it is empty). No signature check of the feed or of
  package signatures was seen in the client, so trust rests on TLS and on who can write the release.
- **TLS:** the vendored agent uses the platform certificate store (issue 121).
- **Watcher:** not recorded.

## 8. Upgrade path

- **Previous pin:** not recorded.
- **Next pin watched:** the 1.3 line. Its notes list restoring the previous version when `current` cannot be replaced, and
  `--noStub`. Re-apply `VENDORED.md` and the unlisted agent change, or drop them if upstream covers them.

## 9. Performance & cost notes

From `installer.rs` comments, not re-measured: a delta was about 10 MB and a full package 39 MB on releases up to 0.8.0.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/velopack-client-1.2.161.md](../sources/normalized/velopack-client-1.2.161.md): https://github.com/velopack/velopack.docs/tree/master/docs, retrieved 2026-12-21
- [normalized/velopack-packaging-ci.md](../sources/normalized/velopack-packaging-ci.md): https://docs.velopack.io/, retrieved 2026-12-21
- `vendor/velopack/VENDORED.md`

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
