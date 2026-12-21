# How the workflows fit together

Owner: `crosscut.trust-boundaries`; `subsystem.build-release` and `expertise.github-actions` are its
other readers. Read from `.github/workflows/` on 2026-12-21; no workflow was run and no run result was
read. The stance against GitHub's guidance is in
[`../best-practices/github-actions.md`](../best-practices/github-actions.md); the steps of a release
are in [`../runbooks/release.md`](../runbooks/release.md).

| Workflow | Trigger | Does | Token and secrets |
|---|---|---|---|
| `ci.yml` | pull request, by hand | tests, x64 and ARM64 release builds, Linux checks, `cargo deny` | repository default (not recorded) |
| `cache.yml` | push to `main` that touches a manifest or the lockfile, daily, by hand | fills the Windows build caches | contents: read |
| `fuzz.yml` | daily | five fuzz targets and the Kani proofs | contents: read |
| `release.yml` | push of a `v*` tag | build, sign, pack, publish; then Linux, winget, VirusTotal | contents: write in every job; `SIGNPATH_API_TOKEN`, `WINGET_TOKEN` |
| `virustotal.yml` | called by the release, by hand | scans the release files and adds links to the notes | contents: write; `VT_API_KEY` |
| `sign-test.yml` | by hand | the signing steps without publishing | contents: read; `release` environment |
| `badges.yml` | every six hours | writes the `badges` branch | contents: write |
| `moderate.yml` | issues and comments | hides or closes spam; checks nothing out | issues and pull requests: write |

## Release flow

```mermaid
flowchart LR
  tag["tag v*"] --> build["build<br/>x64, ARM64"]
  build --> release["release<br/>sign, pack, check launcher,<br/>sign installers, publish"]
  tag --> linux["linux<br/>x86_64, aarch64"]
  release --> winget["winget<br/>not for betas"]
  release --> vt["virustotal"]
  release --> lu["linux-upload"]
  linux --> lu
```

- Only `release` and `winget` name the `release` environment. A comment says that it accepts `v*` tags
  and `main` only and that a ruleset lets only the owner create such tags (`release.yml:78-80`). Those
  settings are not in the tree.
- A hyphen in the tag makes a pre-release, which winget skips.
- Two checks guard the package: every packed program has a signer when signing is on, and the root
  `rustyfiles.exe` is byte for byte our launcher.

## Decisions the files explain

- **CI does not run on pushes to `main`.** Work goes there in many small commits a day, the developer's
  PC runs the workspace tests before a push, and a run per commit "only sent mail" (`ci.yml:3-5`).
- **One cache writer.** A tag cannot restore another tag's cache, so every release compiled all
  dependencies again. `cache.yml` now fills one cache on `main` and the Windows jobs only
  read (`cache.yml:3-10`). The two Linux jobs in `ci.yml` do not set `save-if: false`.

## Effects outside a release

`addons.json` and `themes.json` need no workflow: installed copies read them from `main`.
`.github/CODEOWNERS` names them and `.github/`. Whether a review is enforced depends on branch rules,
which are not recorded.
