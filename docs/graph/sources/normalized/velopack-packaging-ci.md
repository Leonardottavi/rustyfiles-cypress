---
source-title: Velopack packaging, signing, deltas, channels, GitHub Actions
source-url: https://docs.velopack.io/
source-maintainer: Velopack
source-version-coverage: "docs branch master as of 2026-12-21; some statements apply to vpk 1.3 and later only"
retrieved: 2026-12-21
license: MIT (velopack.docs repository)
raw: raw/velopack-docs-packaging-signing-2026-12-21.md, raw/velopack-docs-packaging-channels-2026-12-21.md, raw/velopack-docs-packaging-deltas-2026-12-21.md, raw/velopack-docs-packaging-installer-2026-12-21.md, raw/velopack-docs-packaging-operating-systems-windows-2026-12-21.md, raw/velopack-docs-distributing-github-actions-2026-12-21.md, raw/velopack-docs-troubleshooting-faq-2026-12-21.md
reliability: official
---

# vpk: packing and release

## Version matching
- Use the same `vpk` version as the `velopack` library in the app
  (`dotnet tool install -g vpk --version <v>`; needs the .NET 8 SDK or later).
- Only 3-part SemVer 2 versions are supported.

## Channels
- Default channel is the OS short name (`win`). Each OS and architecture needs its own
  channel; the feed file is `releases.{channel}.json`.
- A channel cannot be renamed; superseding it means also publishing the new feed under
  the old name.

## Deltas
- A delta is made when the previous release is in the output directory; in CI fetch it
  with `vpk download github` before `vpk pack`.
- Deltas are zstd patches; no single file may exceed 2 GB.
- `--delta None|BestSpeed|BestSize` (default BestSpeed).
- The client may take the full package instead of a long delta chain.

## Signing on Windows
- Velopack must drive the signing, because its own `Update` and `Setup` binaries are
  signed at different points of packing.
- Options: `--signParams` (signtool arguments without `sign`), `--signTemplate "cmd {{file}}"`
  (`{{file...}}` for batches), `--azureTrustedSignFile`. Since vpk 1.3 the Azure path no
  longer needs signtool and works off Windows; at 1.2.161 it is Windows-only.
- `--signParallel 1` signs one file per call; the default is 10.
- Use absolute paths in signing arguments: the working directory is not guaranteed.
- SmartScreen is reputation based. An OV-signed build can still warn until reputation
  builds. The docs say EV gets instant reputation; that is Velopack's statement and was
  not checked against Microsoft documentation.

## Installer
- `Setup.exe` is one-click, per user, into `%LocalAppData%\{packId}`, no elevation.
  `--installto <dir>` overrides; `--silent` does not launch the app afterwards.
- MSI is optional (`--msi`, `--instLocation PerUser|PerMachine|Either`).
- A root stub exe launches the real one in `current\`. Suppressing it (`--noStub`) appears
  only in the newer pre-release, not in 1.2.161.

## Upload from GitHub Actions
- The documented order is `vpk download`, `vpk pack`, `vpk upload github ... --publish`.
- The job needs `contents: write` to upload with `GITHUB_TOKEN`; private repositories also
  need `--token` on download.
- The example uses a tag-less push trigger and unpinned actions; take the ordering from
  it, not the hardening (see `github-actions-security.md`).

## Local note (read from `.github/workflows/release.yml`, not from upstream)
The workflow replaces Velopack's stub through `--signTemplate` pointing at a script, so
that option is used for substitution while real signing is done by SignPath before and
after packing. This depends on vpk calling the template for the stub; re-check it on any
vpk upgrade.
