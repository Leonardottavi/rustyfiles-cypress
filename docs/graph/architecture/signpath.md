# Code signing with SignPath

Owner: `crosscut.trust-boundaries`. Read from `.github/workflows/release.yml`, `sign-test.yml` and
`.signpath/` on 2026-12-21. No request was made. The outside rules are in
[`../sources/normalized/signpath-github-actions.md`](../sources/normalized/signpath-github-actions.md).

**Whether releases are signed today is not recorded.** The workflow signs only when both the secret
`SIGNPATH_API_TOKEN` and the repository variable `SIGNPATH_POLICY` are set
(`release.yml:83-89`). Without them it publishes unsigned files and nothing fails. `README.md:60,457`
says that the project still waits for the certificate and that the installer is not signed yet.

## Flow

1. `build` uploads the program files as an artifact.
2. Request `binaries`: six PE files for each of x64 and ARM64, before packing.
3. A step refuses any returned PE without a signer certificate, then `vpk` packs the signed files.
4. Request `installers`: the two Setup programs, after packing.

Each request waits for a person's approval in SignPath, up to six hours
(`release.yml:140-142,226-227`). Signing in two rounds is needed because the installer contains the
programs.

## What the configuration fixes

| Rule | Where |
|---|---|
| Only the named files are signed | `.signpath/binaries.xml`, `.signpath/installers.xml` |
| Product name `rustyfiles`, product version equal to the version of the request | same files |
| Project `rustyfiles`; policy from the variable; organization id in the workflow | `release.yml:87-89` |
| The submitting action is pinned to a commit | `release.yml` "Sign binaries" |

A tag that does not match `Cargo.toml` would be refused by the version rule (inference); with signing
off, nothing notices.

## Changing it

- `sign-test.yml` repeats the `binaries` request without publishing. Its steps are a copy, so change
  both files.
- A new shipped program must be added to `binaries.xml`, or it goes out unsigned or fails the signer
  check.
- `scripts/vpk-sign.ps1` is not a signer. It uses Velopack's signing hook to put our launcher in place
  of the stub ([ADR-0004](../decisions/adr-0004-own-launcher.md)).

## Open

- Whether the SignPath Foundation terms accept the vendored, changed Velopack in a signed package, and
  whether the published privacy and signing texts satisfy them: not assessed. A question for `legal`.
- Who approves requests: not recorded.
