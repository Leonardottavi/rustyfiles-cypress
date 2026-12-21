# Plan of record (grill.md)

Opened 2026-12-21 by CYPRESS growth. It records what growth read, what it did
not, and what is open. No application change is planned or approved yet. Every
finding about the application comes **from static reading and was not
reproduced**: growth built nothing, ran nothing and changed no code.

The growth ledgers and `corrections.md` are in `.cypress/growth/`, which git
ignores. What later work needs from them is written here with its source path.

## 0. Metadata
- Project: rustyfiles, a Rust/GPUI file manager for Windows; macOS and Linux work is in the tree
- Feature or goal: first knowledge graph (growth)
- Date: 2026-12-21
- Owner: the repository owner
- Current phase: grown; first growth delivered 2026-12-21.
- Design readiness: not applicable, no increment is approved
- Related documentation: `docs/graph/index.md`, `docs/graph/sources/index.md`
- Related specs: none exist, see `docs/graph/specs/index.md`

## 1. Artifact Discovery
- Existing files inspected: nine boundaries, read by sampling: `crates/` (all 19 crates), `macos/`, `packaging/`, `scripts/`, `tools/`, `fuzz/`, `vendor/velopack/`, `.github/workflows/`, `Cargo.toml`, `Cargo.lock`, `crates/rf-mac/Cargo.lock`, `deny.toml`, `addons.json`, `themes.json`
- Existing docs inspected: `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `PRIVACY.md`, `README.md`, `LICENSE`, `docs/nearby-protocol.md`; `docs/design/*.md` were found and mostly not read
- Existing tests inspected: names and locations under `crates/*/src`, `crates/*/tests` and `fuzz/fuzz_targets/`; none was run
- Existing specs inspected: none — no spec exists; searched paths are in `docs/graph/specs/index.md`
- Existing architecture signals: `Cargo.toml` workspace members, `.github/workflows/release.yml`
- Libraries already wikified: `docs/graph/libraries/index.md` is the list
- External sources downloaded: `docs/graph/sources/index.md` is the list
- Constraints discovered: `AGENTS.md` (contributor rules), the `plant:` block in `docs/graph/index.md` (owner facts)

## 2. Shared Understanding
This entry gives later sessions a starting point: the evidence growth used, the
gaps it left, the findings to check, and one small increment to do first.
Success means the next session can pick a row in §12 or a candidate in §16 and
find the code without repeating the survey. Fixing any finding is outside this
entry.

## 3. User Goal
- Primary user: whoever maintains rustyfiles, and the agents working for them
- Primary outcome: a graph that answers where things are and what is unsafe to assume
- Acceptance criteria: §13
- Non-goals: application changes, a legal reading, an upstream pull request

## 4. Operating Constraints
- Security constraints: `SECURITY.md` asks for private reports. Several §12 rows describe possible weaknesses, so this file must not reach a public pull request or issue
- Data constraints: synthetic data only in tests
- Maintenance constraints: `AGENTS.md` keeps plans, notes and tool settings out of upstream pull requests
- Compliance constraints: no legal corpus, jurisdiction undecided: `docs/graph/legal/index.md`

## 5. Research Summary
- Best sources: `docs/graph/sources/index.md`, one row per source with version and reliability
- Wikified libraries: `docs/graph/libraries/index.md`
- Key findings: the upstream facts that touch this code are §12 rows 1, 2 and 10 to 15
- Conflicts or uncertainty: the locked GPUI crate is a project fork that was not read; its upstream documentation was

Increment 1 depends on no library page.

## 6. Decisions Made
| Decision | Rationale | Evidence | Reversibility | Refutation | ADR | Date |
|---|---|---|---|---|---|---|
| Carry no legal corpus | owner's choice; reason not recorded | `.cypress/seed.json` | reversible | — | — | 2026-12-21 |
| Growth changes no application code | growth writes knowledge only | `docs/graph/protocols/grow.md` | reversible | — | — | 2026-12-21 |

`Design latitude:` is not classified, because no design work has started.

## 7. Options Considered
Not applicable: nothing was designed. The order of §9 is argued there.

## 8. Architecture Plan
Not applicable: no architecture change is planned. The current architecture is
in `docs/graph/architecture/`.

## 9. Implementation Plan

One increment is proposed. It waits for the owner's go-ahead.

### Increment 1 — A failed picture rotation keeps the user's picture
- Tier: T2, contained lane: one function, no new dependency, reversible, no spec over it. It becomes T3 if the work turns into a shared file-replace helper
- Why first: the possible loss is a user's file, and the change is one error branch
- Spec contracts: none (T2 contained lane); the reproduction and a why-record stand in
- Files touched: `crates/rf-win/src/rotate.rs`
- Tests to write (RED): a test for the error branch of `rotate_pixels`: when the replace fails and the original is gone, the finished temporary file survives and is found by the user. Error 1176 is hard to provoke, so the test needs the replace step passed in or its outcome decided by a separate function
- Behavior added: the temporary file is deleted only when the original is still there; passing a backup name to `ReplaceFileW` is the alternative to weigh
- Gate: `cargo test -p rf-win rotate` (inferred, not executed), then the project's gates in `docs/graph/runbooks/verification.md`
- Rollback path: revert the commit; no stored format changes
- Effort: medium-low
- Phase: RED
- Depends on: none

## 10. Verification Plan
Covered by the project's standard gates: `docs/graph/runbooks/verification.md`.
CI runs on pull requests and by hand only, and `release.yml` runs no tests, so a
local run is the only check on work that goes straight to `main`.

## 11. Risks and Mitigations
Not applicable: no approved plan to carry risk. Possible defects are open rows
in §12. None has been put to `devils-advocate`.

## 12. Open Questions

Rows 1 to 20 are findings from static reading, not reproduced. "Resolve" names
the first check, because each finding has to be confirmed before it is fixed.

| # | Question | Why it matters | Current assumption | How to resolve | Owner | Pinned by |
|---:|---|---|---|---|---|---|
| 1 | Can a failed rotation lose the picture? `crates/rf-win/src/rotate.rs:140-142` calls `ReplaceFileW` without a backup name and deletes the temporary file on any error | Microsoft documents that error 1176 without a backup can leave only the replacement | possible data loss | increment 1 | implementer | — |
| 2 | Is `serde_json` 1.0.154 in `crates/rf-mac/Cargo.lock` reachable through RUSTSEC-2026-0649 or -0650 (fixed in 1.0.157)? | the macOS build has its own lockfile, which CI's deny job appears not to read | affected version, reach unknown | read both advisories against rf-mac's calls, then update the lock | security | — |
| 3 | Does a panic in `rf-dialog` end the program that hosts it? Release sets `panic = "abort"` (`Cargo.toml:213`) | the DLL runs inside other programs' Open/Save dialogs | yes | a release-build fault test in a probe host | security | — |
| 4 | Do the `catch_unwind` guards work in release? `crates/rf-elevate/src/win.rs:449`, and those around image, video and document decoding | under `panic = "abort"` they cannot catch, so a panic ends the process it happens in (for video thumbnails, a separate helper) | they do not | same fault test, per call site | security | — |
| 5 | Should the elevated helper confirm more of a shortcut change? It asks only for target, arguments and working directory (`crates/rf-elevate/src/win.rs:543-556`) | comment, window state, hotkey and icon path change silently on shortcuts other users share | exploitability not established | threat review | security | — |
| 6 | Is `LoadLibraryW("comdlg32.dll")` by bare name safe in `crates/rf-dialog/src/lib.rs:67`? | library search order inside a host process | open question | threat review | security | — |
| 7 | Is add-on integrity strong enough? The SHA-256 comes from the same catalogue as the address, there is no signature, `http://` is accepted (`crates/rf-app/src/addons.rs:740`), and `RUSTYFILES_ADDONS_MANIFEST` works in release builds (`:542`); macOS has `RF_ADDONS_MANIFEST` (`macos/Sources/RustyFiles/Addons.swift:49`) | add-ons are programs that run on users' PCs | integrity rests on the catalogue on `main` | threat review, then a spec | security | — |
| 8 | Correct `PRIVACY.md`? It omits calendar feeds, the theme store, add-on counts and screenshots, and the speed-test POST to `rustyfiles.com`; facts in `docs/graph/legal/user-data-transmission.md` | the README and the code-signing policy refer users to it | the page is behind the code | **do-not-guess**: the wording is the owner's | owner | — |
| 9 | Should Ferry keep a damaged trust file or identity? A corrupt `trusted.json` loads as empty and the next write replaces it (`crates/rf-nearby/src/trust.rs:29`); a new identity is made when either file fails to read (`identity.rs:24`) | pairings are lost without a word | yes, as other stores set the bad file aside | a unit test with a damaged file | security | — |
| 10 | Can a device on the local network crash Ferry through `mdns-sd` 0.13.11? Upstream PR 499 and issue 483 describe daemon panics, fixed in 0.20.3 and 0.21.2, not in 0.13.x | Ferry is off by default, but the network is not trusted | plausible, source read only; no advisory filed | reproduce on an isolated network, then plan the upgrade | security | — |
| 11 | Which `.7z` files fail to open? `sevenz-rust2` is built with `compress` and `aes256` only | BZip2, PPMd, Deflate and Zstd archives probably fail (inferred) | unsupported | open one synthetic file per method | implementer | — |
| 12 | Does `crates/rf-archive` cover the hardening that `sevenz-rust2` 0.24.2 lacks (size bounds, symlinks, extract limits)? | archives are untrusted input | not audited | review `rf-archive` with a hostile sample set | security | — |
| 13 | Which decoders of untrusted files have no fuzzing? The five targets in `fuzz/fuzz_targets/` do not reach `rustdecoder`, FilmCraft or `rf-jxl`; `crates/rf-player/src/png.rs:64` sizes a buffer from the image header with no cap | some of these parsers run inside the program | gap | add targets, cap the size | tester | — |
| 14 | Do the `ureq` calls outside `addons.rs` have the limits they need? 3.5.1 sets no default timeouts; 3.5.2 fixes body limits after decoding and is within the declared range | a stalled or oversized answer | the callers seen set a timeout | review each agent, take the patch release | implementer | — |
| 15 | Can the updater be misled or stuck? The Velopack client checks checksums only (no package signature seen), and its GitHub source reads the 10 newest releases | update trust; ten betas in a row could hide the stable release (inferred) | as described | read `vendor/velopack`, test with a synthetic release list | security | — |
| 16 | Should a release need passing tests and a signature? `release.yml` publishes on a `v*` tag without tests, and skips signing without the token | an untested or unsigned release can ship with no error | as described | owner decision, then a workflow change | reliability | — |
| 17 | Narrow the workflow rights? `release.yml` gives `contents: write` to every job, and several actions use mutable tags | supply-chain exposure | as described | per-job permissions, pinned commits | reliability | — |
| 18 | Do the SignPath Foundation terms fit the modified `vendor/velopack` and the required privacy and signing text? | the signing programme depends on them | not assessed | owner reads the terms; summary in `docs/graph/sources/normalized/signpath-github-actions.md` | owner | — |
| 19 | How does the interface behave under a Windows contrast theme? Upstream GPUI and gpui-component 1.0.0 have no handling; the fork was not read | accessibility | probably unsupported | read the fork, then try it on a window | ui-ux-designer | — |
| 20 | Does GHSA-mrxp-mvfr-53r7 matter for UniFFI 0.32.2? It concerns Kotlin bindings; this project generates Swift | the version is in the affected range | not affected | record the reasoning when the version next moves | security | — |
| 21 | May CYPRESS files travel upstream? `AGENTS.md` forbids plans, notes and tool settings in a pull request | an upstream branch cut from this tree would carry them | keep them out | **do-not-guess**: owner decision | owner | — |
| 22 | Is a program already running as the user in scope? `SECURITY.md` says no; `crates/rf-elevate` defends against exactly that | decides how rows 5 to 7 are rated | unresolved | **do-not-guess**: owner decision | owner | — |
| 23 | Which jurisdiction governs the project? | `docs/graph/legal/index.md` cannot be scoped without it | undecided | **do-not-guess**: owner decision | owner | — |
| 24 | Do the library pages match the real builds? Growth ran no import smoke test for rust, swift, gpui, windows-rs, velopack, ureq, quinn, rustls, mdns-sd, russh, filmcraft, image, zip, sevenz-rust2 or uniffi | `protocol.ingest-library` asks for one per page | pages rest on lockfiles and upstream text | one smoke test per page, when work first touches it | implementer | — |
| 25 | Which gaps of the survey need a second look? See the list below | areas a node may describe thinly | sampled, not read whole | read the area when a task enters it | docs-librarian | — |
| 26 | Extends row 9 (static reading, not reproduced): should the download history and the Mac bookmarks keep a damaged file? `crates/rf-app/src/hd_history.rs:42-56` and `macos/Sources/RustyFiles/Bookmarks.swift:76-90` read it as empty, and the next save overwrites it | the user's list is lost without a word | yes, set the bad file aside as other stores do | a unit test with a damaged file, per store | implementer | — |
| 27 | Can another program claim a pipe first? `crates/rf-win/src/handover.rs:411` and `crates/rf-win/src/statepipe.rs:63` do not ask to be the first instance; the hand-over, single-instance and dialog pipes use the default access rules. Static reading, not reproduced | another program of the user could answer in the app's place | impact not assessed; depends on row 22 | threat review | security | — |
| 28 | Extends row 10: does an `mdns-sd` panic end the whole app? The release profile aborts on panic (inference) | a device on the network could close the Windows or Linux app while Ferry is on | yes | the reproduction of row 10, on a release build | security | — |
| 29 | Extends rows 2 and 14: how is `crates/rf-mac/Cargo.lock` kept in step? It also differs from the root lock in ureq, rustls and rarchive, and only Velopack's requirement keeps ureq from a version that brings `aws-lc-rs` (inference) | the Mac build gets fixes and backends the Windows build does not, and the reverse | drift is unplanned | compare both locks, then update deliberately | implementer | — |
| 30 | Does the Mac update check need a time limit? `update_check` in `crates/rf-mac/src/updates.rs` has none around it; the Windows check has 20 s. Static reading, not reproduced | a stalled server can hold the check | add the same limit | test with a server that never answers | implementer | — |
| 31 | Extends row 14: should `bench_view.rs:418` and `installer.rs:208` in `crates/rf-app/src` use the shared proxy and certificate helper of `addons.rs`? They build their own agents (`hyperdownload.rs:242` does too, but it only calls `127.0.0.1`) | they are likely to fail behind a company proxy (inference) | yes | read each call, then try behind a test proxy | implementer | — |
| 32 | Extends row 13: does a picked icon need decoder limits? `decode_raster_custom_icon` in `crates/rf-app/src/dock/start_button.rs` builds GIF, WebP and PNG decoders without `set_limits`. Static reading, not reproduced | a crafted picture can use much memory; the user picks the file | add the limits | a synthetic oversized picture | implementer | — |
| 33 | Should Ferry listen on IPv6? `crates/rf-nearby/src/lib.rs:198` binds IPv4 only, while discovery can return IPv6 addresses | a device seen only over IPv6 cannot connect | IPv4 only | try two devices on an IPv6-only network | implementer | — |
| 34 | Raise the contrast of `text_tertiary`? Calculated from the token values: 3.3:1 on light, 4.2:1 on dark cards; WCAG 1.4.3 asks 4.5:1 | small text is hard to read for some users | below the floor; not measured on a window | measure on a window, then choose a value | ui-ux-designer | — |
| 35 | Do the Settings switch and button work with a screen reader and the keyboard? `crates/rf-app/src/settings_view.rs:723,877` set no role, name or focus style, and no live-region call was found in `rf-app`. Static reading, not reproduced | Settings may not be usable without a mouse or by ear | gap | try Narrator and Tab on a window | ui-ux-designer | — |
| 36 | Corrects row 17: in `release.yml` only `actions/checkout@v4` is on a movable tag; the movable refs beside a secret are in `sign-test.yml`. Also, the two Linux jobs of `ci.yml` do not set `save-if: false` | row 17 names the wrong file for the pins | pin `sign-test.yml` first; the cache setting is minor | pinned commits; read the cache use of the Linux jobs | reliability | — |
| 37 | List every local change in `vendor/velopack/VENDORED.md`? The shared agent in `vendor/velopack/src/download.rs` (issue 3752) is missing | the next Velopack update can drop the change unseen | the list is incomplete | compare the vendored copy with its upstream release, then complete the list | implementer | — |
| 38 | Extends row 8: `PRIVACY.md` also omits the check of the add-on list every six hours while an add-on is installed | the page is behind the code | **do-not-guess**: the wording is the owner's | with row 8 | owner | — |
| 39 | Correct `README.md:340-341` and the RTL comment in `crates/rf-i18n/src/lib.rs`? They say the layout is not mirrored; `crates/rf-app/src/i18n.rs:12-14` mirrors it, but for the Dock | readers and translators are told the wrong thing | the code is right | look at a window in Arabic, then correct both texts | owner | — |
| 40 | Are the `gpui-fast*` packages of the root lockfile compiled? They come in through `gpui-kit` | they count in the dependency and licence review | not recorded | `cargo tree` for the Windows target | implementer | — |
| 41 | Corrects rows 11 and 12: the project's own `rarchive` reads 7z first, so both concern only the archives it declines. Read in `crates/rf-archive`: names, links, overwriting and, when `max_bytes` is set, total size are covered; checksums and decoder memory were not seen | narrows the review of row 12 | the fallback path is the open part | row 12, on files `rarchive` declines | security | — |
| 42 | Corrects row 31: the two agents do follow a Windows proxy. `crates/rf-app/Cargo.toml:20` turns on `win-system-proxy`, and ureq 3.5.1's default configuration reads the environment proxy, then that one. What they lack is the system certificate store and the per-protocol `ProxyServer` form (`http=..;https=..`) | the failure is narrower: a proxy that puts in its own certificate, or one set per protocol (inference) | use the shared helper of `addons.rs` | with row 31 | implementer | — |
| 43 | Corrects row 35: the Settings switch and button can be reached with Tab and pressed with Enter or Space (`tab_index(0)`, `crates/rf-app/src/settings_view.rs:737,891`). Missing are a role, a name and a focus style of their own; whether the GPUI fork draws a focus mark is not recorded. Static reading, not reproduced | the gap is for screen readers and for seeing the focus, not for keyboard access | gap | with row 35 | ui-ux-designer | — |
| 44 | Narrows row 27: before it sends, the program checks that the pipe's server runs as this account (`server_is_this_user`, `crates/rf-win/src/single_instance.rs:209`, called at `crates/rf-win/src/handover.rs:509`). A name taken by another account receives nothing; another program of the same user is not told apart | only the same-user case is open, which is row 22's question | as described | threat review, after row 22 | security | — |
| 45 | Write library pages for `rarchive` (0.1.2) and the `hadris-*` crates (3.0.0-rc.4)? Both read untrusted files in `crates/rf-archive` and have only a row in `docs/graph/libraries/index.md` | limits, panics and advisories of these parsers are not recorded; `hadris-*` is a release candidate | pages are owed | `protocol.ingest-library`, one page for each family | docs-librarian | — |

Gaps behind row 25:

- `folder_view.rs`, `workspace.rs`, `settings_view.rs`, `dock/`, `shell/` and `snip/` in `crates/rf-app/src` were sampled by search.
- Bodies of extraction code in `crates/rf-archive/src/lib.rs`, and most `crates/rf-core` modules, were read by header and symbol.
- The GPUI fork, FilmCraft and the add-on programs live in other repositories.
- Access rules of the instance and handover pipes, and whether FTP addresses with a password are saved, are not recorded.
- Builds on macOS and Linux, CI history, branch protection and the current signing state are not recorded.
- `docs/graph/source-index.py`, the code anchor and the session ledger fail on native Windows (`os.O_NOFOLLOW`), so code questions here use search. The placed scripts stay unpatched.
- `graph-lint.py --show` needs `PYTHONIOENCODING=utf-8` on this host.

## 13. Done Criteria
For growth: the graph linter passes, every leaf is reached from a node, and
every finding above has an owner. For increment 1: its test failed first, now
passes, and the gates in the verification runbook ran.

## 14. Recommended Next Step
Ask the owner to approve increment 1 (§9), after growth validation closes.

## 15. Changelog
- 2026-12-21: Opened by growth. Evidence, gaps, 20 unreproduced findings, five owner or backlog questions, spec candidates (§16) and one proposed increment.
- 2026-12-21: Growth's librarian pass added rows 26 to 41 of §12 from the correction log. Rows 36 and 41 correct rows 17, 11 and 12; the older rows stay as written.
- 2026-12-21: Growth validation (Phase 6, fix round 1) added rows 42 to 45 of §12. Row 42 corrects row 31, row 43 corrects row 35, row 44 narrows row 27, and row 45 is a new gap. The older rows stay as written. The phase line in §0 was brought up to date.
- 2026-12-21 first growth delivered: see `docs/graph/changelog.md`, "Delivery — First growth of the knowledge graph — 2026-12-21".

## 16. Spec candidates from growth

Behaviours the source shows that deserve a contract when work reaches them.
Each was read in code. None is a spec, and none was tested here.

| Area | Behaviour | Code |
|---|---|---|
| File operations | delete goes to the Recycle Bin or is permanent by a fixed rule, with a question where the bin cannot be used | `crates/rf-app/src/ops.rs:939` |
| File operations | a move deletes the source only after the copy checks out; a replace never leaves a half-written target | `crates/rf-win/src/fastcopy.rs:924`, `macos/Sources/RustyFiles/Transfers.swift:314` |
| File operations | undo and redo, per kind of operation | `crates/rf-app/src/undo.rs:118` |
| File operations | permanent delete never follows links or junctions | `crates/rf-win/src/fastdelete.rs:6` |
| File operations | with no shell window, engine-only operations are refused and never hang | `crates/rf-win/src/engine_guard.rs:79` |
| File operations | a Linux rename never overwrites | `crates/rf-linux/src/platform.rs:1777` |
| Archives | extraction never writes outside the destination and never overwrites unless told | `crates/rf-archive/src/lib.rs:512`, `:607` |
| Archives | a size limit stops an archive bomb; an edit is atomic | `crates/rf-archive/src/lib.rs:1183`, `crates/rf-archive/src/edit.rs:74` |
| Converter | output never replaces a file | `crates/rf-convert/src/lib.rs:338` |
| Settings | a save keeps other writers' keys and unknown keys; a bad value falls back alone | `crates/rf-settings/src/merge.rs:44`, `crates/rf-settings/src/lib.rs:3404` |
| Settings | export carries no private keys, import does not silently apply keys that start programs | `crates/rf-app/src/settings_transfer.rs:19` |
| Ferry | offers admitted by visibility and trust; pairing needs both sides | `crates/rf-nearby/src/transfer.rs:305`, `:902` |
| Ferry | safe paths, staging, and the real name only after every hash matches | `crates/rf-nearby/src/proto.rs:126`, `crates/rf-nearby/src/transfer.rs:681` |
| Ferry | received files are marked as downloaded | `crates/rf-app/src/ferry.rs:578` |
| Add-ons and themes | an install refuses a SHA-256 mismatch and keeps the previous version | `crates/rf-app/src/addons.rs:799`, `crates/rf-app/src/themes_market.rs:95` |
| Updates | an update is applied only on a start the user meant | `crates/rf-app/src/installer.rs:30` |
| Network | a connection happens only as `PRIVACY.md` lists (row 8: not true today) | `docs/graph/legal/user-data-transmission.md` |
| Network | an unknown SFTP host key is asked about, a changed one refused | `crates/rf-win/src/sftp.rs:218` |
| Dialog DLL | any failure to reach the picker shows Windows' own dialog; only rustyfiles may answer | `crates/rf-dialog/src/lib.rs:472`, `crates/rf-dialog/src/ipc.rs:273` |
| Shell guard | a crash loop gives Explorer back and removes the Shell value; the guard never writes it | `crates/rf-shellguard/src/machine.rs:503`, `crates/rf-shellguard/src/win/registry.rs:24` |
| Elevated helper | accepts exact request lines, confirms risky jobs in its own window, lists only names the caller may see | `crates/rf-elevate/src/lib.rs:267`, `:377` |
| Start-up | launch arguments and handover: a launch during quit is neither lost nor doubled | `crates/rf-app/src/lib.rs:1274`, `crates/rf-win/src/handover.rs:189` |
| Start-up | start-up entries run once per sign-in when rustyfiles replaces Explorer | `crates/rf-startup/src/run.rs:150` |
| Clipboard history | items a program marks as excluded are not kept | `crates/rf-core/src/cliphist/privacy.rs:48` |
| Media | a damaged video never takes the file manager down while a thumbnail is made | `crates/rf-app/src/video_thumb.rs:11` |
| Release | a signed release holds no unsigned program; a beta never appears as a stable release | `.github/workflows/release.yml:245` |
