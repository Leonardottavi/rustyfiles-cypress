---
source-title: GitHub Docs - immutable releases, artifact attestations, dependency caching, deployment environments
source-url: https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases
source-maintainer: GitHub
source-version-coverage: "docs main as of 2026-12-21"
retrieved: 2026-12-21
license: CC-BY-4.0
raw: raw/github-actions-immutable-releases-2026-12-21.md, raw/github-actions-attestations-2026-12-21.md, raw/github-actions-caching-2026-12-21.md, raw/github-actions-environments-2026-12-21.md
reliability: official
---

# Releasing from GitHub Actions

## Environments
- Environment secrets reach only jobs that name the environment, and only after its
  protection rules pass.
- Restrict deployment to selected branches and tags; the rule matches `GITHUB_REF`.
- Required reviewers (up to six, one approval enough) are available on public repositories
  for Free, Pro and Team. "Prevent self-review" is optional.
- Administrators can bypass protection rules by default; this can be disabled.

## Caches
- A run restores caches from its own ref, the default branch, and for pull requests the
  base branch. A tag run cannot see another tag's cache.
- Caches are a trust boundary (poisoning). Runs from low-trust triggers that resolve to
  the default branch get read-only access; `cache-mode: write` on them re-opens the risk.
  Do not restore a cache of doubtful origin into a job with secrets or write access.

## Immutable releases (opt-in setting)
- After publication the assets and the tag cannot be changed or deleted (title, notes,
  pre-release and latest flags still can). A tag name cannot be reused.
- Upstream order: create as draft, attach every asset, then publish.
- Inference from `release.yml`, not tested: enabling this would break it, because it
  publishes first and then adds the ARM64 and Linux files (`vpk upload --merge`,
  `gh release upload --clobber`).

## Artifact attestations
- Sigstore-based provenance, SLSA v1.0 Build Level 2 alone (Level 3 with vetted reusable
  workflows). Public repositories write to a public transparency log.
- They do nothing unless someone verifies them (`gh attestation verify`), and they do not
  show an artifact is safe. Attest released binaries and installers, not test builds.
