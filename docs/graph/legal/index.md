# Legal and regulatory index

Scope instruction for `agent.legal`. **This project carries no legal corpus.**
The owner chose that when CYPRESS was placed (`.cypress/seed.json`:
`legal_corpus: no`), so `docs/graph/legal/corpus/` does not exist.

What follows from it:

- `agent.legal` has no entry to cite, so it can record technical facts and must
  refuse every legal claim. No page here states what a law requires of
  rustyfiles.
- Placing the corpus later is the owner's decision (`grow.legal-corpus` in
  `docs/graph/protocols/grow.md`). It is placed whole, and then this page gets a
  scope row for each instrument in it.

## Jurisdiction

| Fact | Value |
|---|---|
| Governing jurisdiction | undecided (`.cypress/seed.json`: `legal_jurisdiction`) |
| National law on disk | none |

## Not carried

Each row names a subject the source raises. It does not say that the subject
applies. For all of them the status is `not carried, not assessed`.

| Instrument or subject | Project fact that raises it |
|---|---|
| GDPR (Regulation (EU) 2016/679) | the program sends data to other computers: [user-data-transmission.md](user-data-transmission.md). One retrieved source exists, [normalized](../sources/normalized/user-data-transmission-gdpr.md); it is background, not a corpus entry |
| ePrivacy rules, EDPB guidance, case law | same fact; nothing retrieved |
| National data-protection law, inside or outside the EU | same fact; jurisdiction undecided |
| Export rules for cryptography | TLS, SSH and AES archive encryption ship in the program (`crates/rf-nearby`, `crates/rf-win/src/sftp.rs`, `crates/rf-archive`); no classification document in the tree |
| Codec patents | decoders for H.264, HEVC, AAC, ProRes and DNx are used or shipped (`crates/rf-player`, `crates/rustdecoder`); no notice found |
| UnRAR licence | `README.md` says the author's RAR reader learned the format from the UnRAR source |
| Open-source licence duties | `LICENSE` (MIT), `deny.toml`, fonts under `crates/rf-app/assets/fonts`, `themes/zed/`, `vendor/velopack/` |
| SignPath Foundation, Microsoft Store and Apple programme terms | signing and packaging in `.signpath/`, `packaging/msix/`, `macos/tools/release.sh`. SignPath terms were retrieved ([normalized](../sources/normalized/signpath-github-actions.md)) and not assessed |

## Project-authored leaves

| Leaf | Kind | Load when | Verified |
|---|---|---|---|
| [user-data-transmission.md](user-data-transmission.md) | technical facts, no legal reading | a change adds or alters a network request, or `PRIVACY.md` is edited | read from source 2026-12-21, not run |

Existing compliance documents: `PRIVACY.md`, `SECURITY.md`, `LICENSE`. No data
processing agreement, SBOM or export statement was found in the top level,
`docs/` or `.github/`.
