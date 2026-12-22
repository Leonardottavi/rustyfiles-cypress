---
source-title: Velopack client library (Rust) - docs, release notes, and the 1.2.161 source as vendored
source-url: https://github.com/velopack/velopack.docs/tree/master/docs
source-maintainer: Velopack
source-version-coverage: "library 1.2.161 (source); docs site unversioned, branch master as of 2026-12-21"
retrieved: 2026-12-21
license: MIT (velopack and velopack.docs repositories)
raw: raw/velopack-docs-getting-started-rust-2026-12-21.md, raw/velopack-docs-integrating-hooks-2026-12-21.md, raw/velopack-docs-integrating-update-sources-2026-12-21.md, raw/velopack-docs-integrating-preserved-files-2026-12-21.md, raw/velopack-docs-integrating-switching-channels-2026-12-21.md, raw/velopack-releases-2026-12-21.json
reliability: official
---

# Velopack 1.2.161: client side

The docs pages carry no version; a behaviour stated there may be newer than 1.2.161.
Statements marked "(source)" come from `vendor/velopack/src`, which is the crates.io
1.2.161 crate plus local changes listed in `vendor/velopack/VENDORED.md`.

## Startup
- `VelopackApp::build().run()` must be the first thing the program does; it may exit or
  restart the process.
- Auto-apply of an already downloaded newer package at startup defaults to on (source);
  `set_auto_apply_on_startup(false)` turns it off.
- `run` reads hook arguments as the first argument plus a version (source).

## Hooks
- Windows runs the main executable with `--veloapp-install`, `--veloapp-obsolete`,
  `--veloapp-updated`, `--veloapp-uninstall`, each with a version.
- Time limits: install and uninstall 30 s; obsolete and updated 15 s. A process that
  overruns is killed.
- Do not show UI in a hook. A hook cannot cancel the install, update or uninstall.
- `VELOPACK_FIRSTRUN` and `VELOPACK_RESTART` mark a normal launch; the app keeps running.

## Update flow
- `UpdateManager::new(source, options, locator)`, then `check_for_updates`,
  `download_updates`, `apply_updates_and_restart`.
- Check and download fail with a not-installed error in a build that was not installed
  from a `vpk` package (for example `cargo run`).
- Leave the channel unset so the installed channel is used. To switch channels set
  `ExplicitChannel`; to move to a lower version also set `AllowVersionDowngrade`, and
  then apply explicitly, because startup auto-apply will not apply a lower version.

## GitHub source
- `GithubSource::new(repo_url, access_token, prerelease)`.
- Without a token the GitHub limit is 60 requests per hour per IP. A token shipped inside
  a client would be readable by every user; do not embed one.
- It asks for page 1 with 10 releases only, sorts by publish date, and drops pre-releases
  after fetching (source). Inference: if the 10 newest releases are all pre-releases, a
  stable client finds no release. Not tested.
- The delta docs page requires that one GitHub release hold only one full package and one
  delta, so that the client can find deltas across releases.

## Integrity and transport (source)
- Downloaded packages are checked against the feed's SHA256, or SHA1 when SHA256 is
  empty. No signature check of the feed or of package signatures was found in
  `download.rs` / `manager.rs`; trust rests on TLS and on who can write the release.
- Stock crate trusts bundled webpki roots; the vendored copy switches to the Windows
  certificate store (platform verifier).
- No request timeout unless `HttpOptions.TimeoutMilliseconds` is set; non-zero builds a
  new agent with `timeout_global`.
- The upstream FAQ says the runtime library, Setup.exe and Update.exe collect no
  telemetry. The `vpk` tool runs its own update check.

## Files on disk (Windows)
- Install root `%LocalAppData%\{packId}`: `current\`, `Update.exe`, a stub exe.
- `current\` is replaced whole at each update. Keep no settings, logs or crash data there.
  Data that must outlive an uninstall goes in `%AppData%\{packId}`.
- A process inside `current`, an open handle, a working directory there, or antivirus can
  block the swap. The updater kills processes running inside `current`, then offers to
  close other lockers; if that fails the old version is started.

## Releases around the pin
- 1.2.161 (2026-09-29, stable): one change over 1.2.158, a Windows architecture check fix
  for systems without `IsWow64Process2`.
- 1.3.39-g8d2844f (2026-10-17, marked pre-release) is newer. Listed there: delta download
  progress, the real error when `sq.version` cannot be written, `--noStub`, restoring the
  previous version when a Windows update cannot replace `current`, a `setup.exe` argument
  fix, a `--signTemplate` escaping fix on Linux and macOS. Review these before moving the
  pin, against the local changes in `VENDORED.md`.

## Advisories
OSV (crates.io, `velopack`) returned none, and the repository's GitHub security-advisory
list was empty, on 2026-12-21.
