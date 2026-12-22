# Release

How rustyfiles goes from a commit to installed copies. Read from the source on
2026-12-21; `discovered, not executed`. The workflow is `.github/workflows/release.yml`.

A release is real production: installed copies look for updates every two hours
while automatic updates are on (`crates/rf-app/src/installer.rs`,
`spawn_checks`), and there is no way to take one back (`rollback.md`).

## Before releasing

`method.release-posture` §2 sets the bar. Where this project stands:

| Condition | State |
|---|---|
| Gates green on the exact artifact | absent (2026-12-21): `release.yml` builds again from the tag and runs no tests. Run `verification.md` on the commit to be tagged; that tests the commit, not the files shipped |
| Rehearsed rollback | absent (2026-12-21): see `rollback.md` |
| Tag matches the version | checked by nothing. The packages take the tag, the programs take `[workspace.package] version` in `Cargo.toml`. Compare them by hand |
| `vpk` matches the `velopack` crate | by hand: `release.yml`, `macos/tools/release.sh`, `crates/rf-app/Cargo.toml` and `vendor/velopack` move together |
| Signing set up | not recorded. Without the secret `SIGNPATH_API_TOKEN` or the variable `SIGNPATH_POLICY` the release is built unsigned and nothing fails |

## Boundaries

- **Who:** pushing a `v*` tag is the release. `release.yml` says a ruleset lets
  only the upstream repository's owner create one. That setting is on GitHub and
  was not checked. An agent never pushes a tag on its own.
- **Which repository:** the workflow publishes to the repository it runs in.
  This plant's `origin` is a fork, while installed copies read releases from
  `gelenmedya/rustyfiles` (`installer.rs`, `REPO`). Whether Actions, secrets or
  the ruleset exist in the fork is not recorded. Do not push a `v*` tag there
  to try things out.
- **Credentials, names only:** `SIGNPATH_API_TOKEN`, `WINGET_TOKEN`,
  `VT_API_KEY`, in GitHub secrets.
- **Released without a tag:** `addons.json` and `themes.json` are read live from
  upstream `main`. Merging a change to them reaches users at once
  (`crosscut.trust-boundaries`).

## Procedure

1. Run the gates of `verification.md` on the commit to be tagged.
2. If signing matters for this release, run the `Signing test` workflow by hand
   (`.github/workflows/sign-test.yml`, policy `test-signing`). It publishes
   nothing.
3. The owner pushes the tag: `vX.Y.Z` for a release, `vX.Y.Z-beta.N` for a beta.
   A hyphen makes it a GitHub pre-release.
4. The workflow then does the rest:
   - `build`: x64 and ARM64 program files.
   - `release`: signs the programs when signing is set up, packs with `vpk`,
     checks that our launcher replaced Velopack's, signs the installers,
     publishes x64, then adds ARM64.
   - `linux`, `linux-upload`: `.deb`, `.rpm`, AppImage and their checksums.
   - `winget` (never for a beta) and `virustotal`.
5. With signing on, approve each request in SignPath. The job waits up to six
   hours at each of the two signing steps.
6. macOS is separate and by hand, on a Mac with the Developer ID certificate and
   the notary profile: `macos/tools/release.sh`, then the `gh release upload`
   line in its header, after the Windows release exists.
7. To announce an important fix loudly, put the line
   `<!-- rustyfiles: important -->` in the release notes (`installer.rs`,
   `IMPORTANT_MARK`).

There is no migration step: users' settings files are migrated by the new
version on the user's PC when it loads them.

## After the release

No smoke test exists in the workflow: no installer or Linux package is
installed or started (searched `.github/workflows/`). What can be read:

- each job's own result, since the jobs do not matter equally;
- the release page: Windows x64 and ARM64 files, Linux packages with
  `rustyfiles-linux-SHA256SUMS`, and the VirusTotal links at the end of the notes.

Steps for the Microsoft Store (`scripts/msix-pack.ps1` only packs), Scoop,
Homebrew and SourceForge are not recorded in this tree. When running
`msix-pack.ps1`, pass `-Stage`: without it the script uses the system temp folder.

## Outcomes that look wrong and are not

- `Previous release (for delta updates)`, red step in a green job: designed
  (`continue-on-error`). The release has no delta package.
- `winget` does nothing: designed when `WINGET_TOKEN` is missing or the package
  is not in winget yet. The notice in the job says which.
- `virustotal` does nothing: designed when `VT_API_KEY` is missing.
- One Linux architecture is missing: designed. `linux-upload` publishes what was
  built, so the build that failed still needs a look.

The reverse also happens: a green release with unsigned files. Read the `Sign
binaries` step; skipped means unsigned.

## Records

### Release <version / tag> (YYYY-MM-DD)
- Commit and tag: `<sha, tag>`; version in `Cargo.toml`: `<the same>`
- Gates: `verification.md` increment `<title>`
- Signed: `<yes | no>`
- Channels updated: `<GitHub, winget, macOS, ...>`
- Previous release, and whether it carries the defect this one fixes: `<tag, yes | no>`
- Outcome: `<result>`

<!-- Append a section per release; past records stay as written. -->
