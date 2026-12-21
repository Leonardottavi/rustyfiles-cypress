---
source-title: SignPath - GitHub trusted build system, action inputs, artifact configuration, Foundation terms
source-url: https://docs.signpath.io/trusted-build-systems/github
source-maintainer: SignPath
source-version-coverage: "action v3.2 (a2c5b60, pinned here); docs and terms unversioned as of 2026-12-21"
retrieved: 2026-12-21
license: see source (docs and terms are vendor content; the action repository declares no license)
raw: withheld - no licence permitting a copy was found, and the pages were read through a summarising fetch
reliability: official
---

# SignPath signing from GitHub Actions

Read through a summarising fetch: confirm exact wording at the URLs before quoting.
Other sources: https://github.com/SignPath/github-action-submit-signing-request/blob/v3.2/action.yml,
https://docs.signpath.io/artifact-configuration/reference, https://signpath.org/terms,
https://docs.signpath.io/changelog/?component=github_actions_action

## Flow
Upload the unsigned files with `actions/upload-artifact` (step with an `id`), then submit
with `signpath/github-action-submit-signing-request`, passing its `artifact-id`. SignPath
checks that a workflow built the artifact, takes origin data from GitHub rather than the
script, and for open-source projects requires all preceding jobs on GitHub-hosted runners.

## Inputs at v3.2 (runs on node24)
- Required: `api-token` (a submitter's token), `organization-id`, `project-slug`,
  `signing-policy-slug`, `github-artifact-id`.
- `artifact-configuration-slug` optional. `parameters`: one `name: <JSON string>` per line.
- `wait-for-completion` true; `wait-for-completion-timeout-in-seconds` 600 (raise it when
  approval is manual); service-unavailable 600; download 300.
- `output-artifact-directory`: unset means the signed files are not downloaded.
- `github-token` defaults to `github.token` and needs `actions: read`, `contents: read`.
- `skip-decompress` false; set only with an upload using `archive: false`.
- `connector-url` default in action.yml v3.2 is `.../GitHubActions/GitHubCom`; the docs
  table shows `.../GitHub/GitHubCom`. For the pinned SHA, action.yml is what runs.

## Artifact configuration
- A default upload arrives as a ZIP, so the root is `<zip-file>`.
- `pe-file` / `pe-file-set` with `<authenticode-sign />` (SHA-256 by default, replaces
  existing signatures unless `append="true"`).
- PE restrictions include `product-name` and `product-version`; parameters are declared in
  `<parameters>` and used as `${name}`.

## Pipeline policies (optional)
- `github-build-policies` (e.g. forbid re-run builds, require GitHub-hosted runners) and
  `github-scm-policies` (required branch ruleset rules). Evaluation covers at most 3
  re-runs.
- The official page names no file path for the policy YAML; none is claimed here.

## Foundation terms for free certificates
- OSI licence, no proprietary parts, actively maintained and already released.
- Sign only your own binaries, built from your source. Do not sign upstream binaries;
  unsigned ones may be included in packages. A modified fork has extra conditions.
- Every release needs manual approval; MFA for all members on SignPath and the repository.
- Name Authors, Reviewers and Approvers.
- A "Code signing policy" section on home and download pages with the line "Free code
  signing provided by SignPath.io, certificate by SignPath Foundation", the roles, and a
  privacy statement (link a policy, or state that nothing is sent to other networked
  systems unless the user or installer asks).
- Software sending data to unspecified systems needs a privacy policy, shown during
  installation, with a way to disable it. Warn before changing system configuration; every
  install method needs an uninstall.
- Product name and version metadata must be enforced, identical across a build.
- Breach can end the subscription and revoke the certificate, also retroactively.

## Versions and advisories
- 3.2.0 (2026-11-20): maximum polling interval cut to 60 s. 3.3.0 (2026-12-17):
  dependency updates. No security fix is listed for either.
- OSV listed no advisory on 2026-12-21.

## Questions for the authoring pass (not verified)
- The vendored `velopack` crate is a modified upstream library compiled into the binaries;
  check it against the upstream-fork and own-binaries conditions.
- Vendor binaries written by Velopack (`Update.exe`, stub) are upstream binaries in the
  package; the terms allow unsigned inclusion, and signing them needs a reading.
