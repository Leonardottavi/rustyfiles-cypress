---
source-title: GitHub Docs - Secure use reference; workflow permissions; actions/checkout v4 README
source-url: https://docs.github.com/en/actions/reference/security/secure-use
source-maintainer: GitHub
source-version-coverage: "docs main as of 2026-12-21 (unversioned service documentation); checkout README at v4"
retrieved: 2026-12-21
license: CC-BY-4.0 (github/docs prose); MIT (actions/checkout)
raw: raw/github-actions-secure-use-2026-12-21.md, raw/github-actions-checkout-readme-v4-2026-12-21.md; the workflow-syntax `permissions` section was read from docs.github.com and not snapshotted
reliability: official
---

# GitHub Actions hardening

## Token permissions
- Grant the minimum; default the repository to read-only and raise per job.
- A top-level `permissions` applies to all jobs. Naming any permission sets every unnamed
  one to `none`.
- `pull_request_target` gets a read/write token even from a public fork.

## Third-party actions
- One compromised action in a job can reach secrets and the token.
- Pin to a full-length commit SHA; a tag can be moved. Where workflow lockfiles are
  available, GitHub calls them the stronger measure.
- Audit the action's source. Check the SHA comes from the action's own repository.
- Dependabot vulnerability alerts need semantic-version refs: SHA-pinned actions get no
  alerts. Version updates are a separate feature.

## Script injection
- Do not expand `${{ }}` values that others can influence (titles, bodies, branch names,
  ref names) inside `run:`. Pass them through `env:` and quote the shell variable, or use
  an action input.

## Untrusted code
- Avoid `pull_request_target` and `workflow_run`; never check out pull request code in
  them. Treat artifacts from other workflows with caution.

## Secrets
- Anyone with write access can read repository secrets.
- Redaction is not guaranteed. Do not use JSON or other structured blobs as one secret;
  mask derived values with `::add-mask::`; delete logs and rotate after exposure.
- Put high-value secrets in an environment with required reviewers.

## Runners and checkout
- GitHub-hosted runners are ephemeral. Self-hosted runners should almost never serve a
  public repository.
- `actions/checkout` v4 stores the token in the local git config until post-job cleanup;
  set `persist-credentials: false` when the job does not push.

## Advisories
- `actions/download-artifact` before 4.1.3: arbitrary file write from a crafted artifact
  (GHSA-cxww-7g56-2vh6). The workflows here pin v8.0.2.
- OSV (GitHub Actions) listed nothing for checkout, upload-artifact, rust-cache or the
  SignPath action on 2026-12-21.

## Local observations (from `.github/workflows/`, for the authoring pass; not audited)
- SHA-pinned and matching their tags: upload-artifact v7.0.2, download-artifact v8.0.2,
  rust-cache v2.9.3 (`d1527c8`), SignPath action v3.2.
- Mutable refs remain, among them `actions/checkout@v4` (latest release is v7.0.1),
  `dtolnay/rust-toolchain@stable`, `@nightly`, `Swatinem/rust-cache@v2`,
  `cargo-deny-action@v2`, `kani-github-action@v1`.
- `release.yml` declares `contents: write` at workflow level, so build and Linux jobs get
  it too. It also expands `github.ref_name` inside `run:` scripts.
