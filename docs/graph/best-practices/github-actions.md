# GitHub Actions: the standard and this project's stance

Read on 2026-12-21 against the unversioned GitHub and SignPath documentation of that day. "Measured" means read in the workflow
files; no workflow was run. How the workflows fit together is `../architecture/github-actions.md`.

## The standard

| # | Point | Source |
|---|---|---|
| 1 | Give the token the least permission, per job; read-only by default | [security] |
| 2 | Pin third-party actions to a full commit SHA; tags can be moved | [security] |
| 3 | Do not expand values others can influence inside `run:`; pass them through `env:` | [security] |
| 4 | Do not run pull request code under `pull_request_target` or `workflow_run` | [security] |
| 5 | Keep high-value secrets in an environment with protection rules | [security], [release] |
| 6 | Set `persist-credentials: false` on checkout when the job does not push | [security] |
| 7 | Do not restore a cache of doubtful origin into a job with secrets or write access | [release] |
| 8 | With immutable releases: draft, attach every file, then publish | [release] |
| 9 | Artifact attestations help only when someone verifies them | [release] |
| 10 | SignPath Foundation: approve every release by hand, enforce product name and version, sign only own binaries, publish the policy and privacy text | [signpath] |

## Where this project stands

| # | Stance | Evidence |
|---|---|---|
| 1 | Partly. `cache.yml`, `fuzz.yml` and `sign-test.yml` are read-only. `release.yml` grants `contents: write` to every job, the build and Linux jobs included. `ci.yml` declares nothing, so the repository default applies (not recorded) | `release.yml` top-level `permissions`; `ci.yml` |
| 2 | Partly. In `release.yml` only `actions/checkout@v4` is on a tag. `ci.yml`, `fuzz.yml` and `sign-test.yml` also use tags or branches for the Rust toolchain, `rust-cache`, `cargo-deny-action` and the Kani action. `sign-test.yml` does so in the `release` environment, beside the signing token | `uses:` lines |
| 3 | Departs. `release.yml` expands `github.ref_name`, and the version taken from it, inside `run:` scripts. A comment says only the owner can create a `v*` tag; that ruleset is not visible in the tree | `release.yml` steps "Version", "Pack", "Publish" |
| 4 | Meets. Neither trigger is used. `moderate.yml` runs on comments with write access to issues, but checks nothing out | `on:` blocks; `moderate.yml` header |
| 5 | Partly. The signing and winget jobs use the `release` environment. Its rules are described in comments only. The VirusTotal call uses `secrets: inherit` | `release.yml` |
| 6 | Departs. No checkout sets it | all `actions/checkout` steps |
| 7 | By design. The release build restores a cache made on `main` by `cache.yml` and saves none. That build job holds the write token (point 1) | `release.yml` "Build cache"; `cache.yml` |
| 8 | Would break. The x64 files are published first; ARM64, Linux and checksum files are added afterwards. Whether the setting is on is not recorded | `release.yml` "Publish", "Publish (ARM64)", `linux-upload` |
| 9 | Absent. No attestation step; Linux files get a SHA-256 list | `release.yml` "Checksums" |
| 10 | Approval, name and version rules are configured. When signing is on, a check refuses files without a signer | `.signpath/*.xml`; `release.yml` "Use the signed binaries" |

## Sharp edges

- The release workflow runs no tests, and `ci.yml` runs only on pull requests and by hand. Tests on pushes to `main` are left to the
  developer's PC, per the header of `ci.yml`.
- Signing is skipped without a failure when the token or `SIGNPATH_POLICY` is missing. The release then goes out unsigned, which the
  workflow's comment states as intended.
- Nothing compares the tag with the version in `Cargo.toml`. With signing on, SignPath's version rule would reject a mismatch
  (inference).
- `sign-test.yml` and `release.yml` share the signing steps by copy, so a change to one has to be made in the other.
- SHA-pinned actions get no Dependabot vulnerability alerts, so someone has to watch them. Who does is not recorded.

## Departures

None is recorded as an owner decision. Points 1, 2, 3 and 6 are open findings, not accepted deviations. The reasons are not recorded.

## What was not measured

- Repository settings: branch and tag rules, environment protection, default token permission, immutable releases.
- Whether signing is switched on, and whether any workflow passes today.
- The SignPath terms on modified upstream code, against the vendored Velopack, and on the published policy and privacy text.
- The source of any third-party action.

[security]: ../sources/normalized/github-actions-security.md
[release]: ../sources/normalized/github-actions-release.md
[signpath]: ../sources/normalized/signpath-github-actions.md
