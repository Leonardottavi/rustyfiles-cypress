---
id: subsystem.build-release
tier: 2
kind: subsystem
title: build-release — workspace, dependencies, CI, packaging, signing and publishing
repo: .github
owns:
  - build-release.menu
  - build-release.workspace-shape
  - build-release.dependency-policy
  - build-release.release-chain
  - build-release.live-catalogues
requires:
peers:
  - expertise.github-actions
  - expertise.velopack
  - expertise.rust
  - subsystem.cross-platform
  - subsystem.process-boundaries
  - crosscut.trust-boundaries
libraries:
  - velopack
artifacts:
  - runbooks/verification.md
  - runbooks/release.md
  - runbooks/rollback.md
  - runbooks/local-development.md
  - runbooks/operations.md
  - runbooks/incident-response.md
  - tools/index.md
  - architecture/github-actions.md
  - libraries/index.md
load_when:
  - "editing Cargo.toml, Cargo.lock, deny.toml, .cargo/**, vendor/**, .github/**, packaging/**, scripts/**, .signpath/**"
  - "release, publish a release, publish a version, tag, CI workflow, code signing, SignPath, winget, installer package, fix the installer, installer bug"
  - "cargo dependency, crate dependency, dependency version, bump a dependency, lockfile, cargo deny, licence policy, vendored crate"
  - "addons.json, themes.json, add-on catalogue, theme catalogue"
  - "incident, bad release, users report a crash, log file, crash log, project script"
  - "build profile, static CRT, delay load, ARM64 build, how do I build, how do I run the tests"
  - "source-index.py fails, code-anchor.py refuses, graph-lint.py crashes, graft-ready.py, UnicodeEncodeError, O_NOFOLLOW, PYTHONUTF8"
est_tokens: 1050
---

# build-release

## What this is

Everything that turns the source into what users install: the Cargo workspace,
its lockfile and patches, the workflows, packaging, signing, and the two
catalogue files that installed copies read directly.

## What you must know

**Workspace** (`Cargo.toml`)

- Members: 18 crates under `crates/` and `tools/gpustress`. Excluded:
  `crates/rf-mac`, `macos`, `vendor/velopack`, `fuzz`; `rf-mac` and `fuzz` have
  their own lockfiles.
- All GPUI crates are patched to one revision of the project's fork: move them
  together. `velopack` is patched to `vendor/velopack`, whose local changes are
  listed in `VENDORED.md`.
- Release profile: thin LTO, `panic = "abort"`, stripped. Consequence: a panic
  ends the whole process, including a foreign app that loaded the dialog DLL.
- The C runtime is linked statically for Windows (`.cargo/config.toml`, issue 448).
- No toolchain file and no `rust-version`: the compiler floats with stable.

**Dependencies.** `deny.toml` allows permissive licences and MPL-2.0, refuses
GPL and AGPL, and lists the allowed git sources. `ring` is used rather than
`aws-lc-rs` because the ARM64 build cannot assume its build tools
(`crates/rf-app/Cargo.toml:19`). Pins are in `libraries/`; the kernel sends a
new dependency through `protocol.ingest-library`, and `AGENTS.md` wants it asked
in the issue first.

**Release chain** (`.github/workflows/release.yml`): a pushed `v*` tag builds x64
and ARM64, signs through SignPath when the token and policy exist, packs with
`vpk`, uploads to GitHub Releases, then winget and VirusTotal; Linux packages
are a separate job. A hyphen in the tag makes a pre-release. ARM64 has its own
update channel. The macOS files are made and uploaded by hand.

**CI** (`ci.yml`) runs on pull requests and by hand, not on pushes to `main`.

**Live catalogues.** Installed copies fetch `addons.json` and `themes.json` from
`main`, so a commit there is a release to users. `.github/CODEOWNERS` guards
both and `.github/`. A changed `theme.toml` needs its new SHA-256 in
`themes.json`; the hashes depend on LF line endings.

## Leaves

- `runbooks/verification.md`: load when choosing or running a gate
- `runbooks/release.md`: load when publishing, tagging or signing
- `runbooks/rollback.md`: load when a bad release or catalogue change is out
- `runbooks/local-development.md`: load when building or trying the app locally, or when a CYPRESS script fails on Windows
- `runbooks/operations.md`: load when asked what runs unattended, or where logs and state are
- `runbooks/incident-response.md`: load when users are hurt by something already published
- `tools/index.md`: load before writing a script: it lists the project's own
- `architecture/github-actions.md`: load when a workflow, its token or its triggers change
- `libraries/index.md`: load when looking up a pin or whether a dependency has a page

## Sharp edges

From static reading on 2026-12-21, not reproduced:

- `release.yml` runs no tests, and nothing compares the tag with the workspace
  version.
- Signing is skipped without an error when its token or policy is missing.
  Whether releases are signed today is not recorded; the README says the
  installer is not (`README.md:457`).
- The x64 CI release build covers `rf-app` and `rf-dialog` only. `cache.yml` adds
  `rf-shellguard` and `rf-elevate`, on `main` and only when its cache misses. So
  `rf-launcher` first builds for x64 in release mode at release time, unless someone
  runs `sign-test.yml` by hand before the release (`sign-test.yml:34`).
- `release.yml` gives `contents: write` to every job. `sign-test.yml` uses
  movable action refs beside a secret.
- The `vpk` tool, the `velopack` pin and `vendor/velopack` must move together.
- CI's dependency check covers the root lockfile, not those of `rf-mac` or `fuzz`.
- A newly imported DLL loads at start unless added to the delay-load list
  (`crates/rf-app/build.rs`).
- `scripts/install.ps1 -Default` and `tools/*.ps1` change the real user's
  registry or desktop: never run them as a test.

## Where the code is

`Cargo.toml`, `deny.toml`, `.cargo/config.toml`, `vendor/velopack`,
`.github/workflows`, `.signpath`, `packaging`, `scripts`, `tools`,
`addons.json`, `themes.json`.

## Neighbours

- `expertise.github-actions`: when a workflow changes.
- `expertise.velopack`: when updates, channels or the vendored copy change.
- `expertise.rust`: for test and build idiom.
- `subsystem.cross-platform`: Linux and macOS packaging sources.
- `subsystem.process-boundaries`: the launcher that replaces Velopack's stub.
- `crosscut.trust-boundaries`: when a download, hash, signature or secret is involved.
