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

### Wave 1 under the owner's master directive (added 2026-12-21)

The owner's directive of 2026-12-21 authorizes implementation and the repair of existing defects, which
is the go-ahead increment 1 waited for. Four read-only audits ran the same day; their findings are
static readings. Each item below is a T2 contained defect fix unless it says otherwise, and needs a
failing check first where the logic can be separated from a window or a network.

| # | Defect | Files |
|---|---|---|
| 2 | A delete whose first item is on the network permanently deletes the local items in the same selection | `crates/rf-app/src/ops.rs` |
| 3 | A soft reload that fails shows an empty or cut folder with no error; a network-path error is matched as "folder gone" | `crates/rf-app/src/folder_view.rs` |
| 4 | Back, forward and jump keep the filter text, hiding files in the folder reached | `crates/rf-app/src/folder_view.rs`, `workspace.rs` |
| 5 | Files dropped on a desktop shortcut to cmd or PowerShell skip the argument guard (security boundary: T3, reviewed by `security`) | `crates/rf-app/src/shell/desktop/operations.rs`, `program_launch.rs` |

Order: increment 1 and row 2 first (user data), then 3 and 4, then 5.

Review and security passes on wave 1 found further defects (desktop shortcut quoting, a second rotation
deleting the kept copy, shells reached through a launcher, a second quote parser, archive grouping);
all were fixed in the same wave. Accepted residual: a renamed `cmd` is not recognised by the drop guard.

Wave 2, after wave 1 is green: watcher reload that never finishes, stale BitLocker error, re-sorting on
the interface thread (`folder_view.rs`); contrast theme, Windows text size, tertiary text contrast,
switch and button names, the Dock auto-hide wording. Wave 3, specs first: custom actions in the context
menu, Left dock, Dock keyboard access, the crashing-extension guard.

Later slices, not yet designed: custom actions in the context menu with matching conditions; Left dock;
keyboard access to the Dock; screen-reader names, contrast themes and Windows text size; a guard against
a crashing shell extension; retry for failed operations; long-path behaviour.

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
| 46 | Should a change noticed while a folder first loads be kept? `soft_reload` in `crates/rf-app/src/folder_view.rs` returns while `loading` is set, and nothing remembers the notice. Static reading, not reproduced | a file made during a slow first load can stay missing from the list until the next change or F5 | remember it and read once more after the load, as `soft_again` does for a refresh | a check on the decision, then a slow folder on a window | implementer | — |
| 47 | Add a retry for failed file operations? None exists | the user has to find and redo what failed | wanted (directive slice, §9) | `protocol.specify`, with the partial-failure cases | product | — |
| 48 | Do long paths (over 260 characters) work in every file operation and view? | Explorer replacement; some shell calls have the old limit | untested | a synthetic deep tree, per operation | tester | — |
| 49 | Import the pins of Windows' Quick Access? They are not imported | a user who moves from Explorer loses the pinned folders | not decided | owner decision, then a spec | product | — |
| 50 | Should Windows' classic context menu be the default? It is not; the app's own menu is | some commands of other programs are one step further away | keep the own menu | owner decision | owner | — |
| 51 | Extends row 4: which decoders still run inside the main process, where `panic = "abort"` lets one bad file end the app? | a crafted or damaged file can close the file manager | some do; the list is not recorded | list the call sites, then a release-build fault test per site | security | — |
| 52 | Does a file drop on the desktop work in a real window? The launch code behind it is tested, the drop itself is not | the guard against file names run as commands sits on this path | works | drop files on a program, a cmd shortcut and a folder, on a window | tester | — |
| 53 | Repair five `rf-win` tests? Four failed before any change (baseline log of 2026-12-21): `our_pdf_is_drawn_by_windows_and_split_into_page_pictures`, `a_page_exported_at_600_dpi_is_wider_than_the_screens_limit`, `look::pdf::tests::renders_a_page`, `git::tests::last_commit_for_repo_and_path`. A fifth, `checked_delete_never_treats_an_unavailable_drive_as_success`, failed in two of the four full runs after it | red tests hide new failures | the page test comes out 1.4 times too large in both directions, so probably display scaling (inference); the git test finds this repository, because the temp folder was inside it; the fifth makes `rf-verify-<process id>` in the temp folder and stops when an older run left one | run at 100 % scaling; set `GIT_CEILING_DIRECTORIES` (verification runbook); a folder name that cannot repeat | tester | — |
| 54 | Which stable Rust builds the pinned GPUI fork? Local `rustc` 1.99.0 needs `RUSTC_BOOTSTRAP=1` and two unstable features (`libraries/rust.md`) | every local build and test result was made with flags CI does not use | a newer stable is needed | install the current stable, build without the flags, then correct the README's minimum | implementer | — |
| 55 | Why does linking `examples\play_window.exe` sometimes fail with LNK1104? | a test run stops for a reason unrelated to the change | cause unknown. Two crates have an example of this name (`rf-player`, `rustdecoder`) and write the same file: a candidate, not tested | build each example alone, then both at once | implementer | — |
| 56 | Finish contrast themes and Windows' text size? The Dock and the window switcher ignore the contrast theme; fixed row heights may clip at large text; some text is set in fixed px and does not grow. From static reading, not seen on a window | accessibility | gaps, listed in `subsystem.app-ui` | look at 150 and 225 percent and at each contrast theme on a window | ui-ux-designer | — |
| 57 | Do SPEC-0001 to SPEC-0004 hold on a real window? All four are `draft`, with sign-offs, runs and screenshots open; the security signature of SPEC-0001 was withheld on 2026-12-22 and is owed again after the last fixes | the code is in the tree before its contracts are accepted | unit tests only. The one real start was a smoke start: release build, a folder of 200 files, 0.27 s of CPU over 30 idle seconds, 67 MB private memory | the run and review checks in each spec's §4, then the sign-offs | tester | — |
| 58 | Is the program faster or lighter than before? No measurement was taken before the change, so none compares | the directive asks for speed; no claim can be made | not known | the same scripted run on `2f98b869` and on the new tree, release builds | reliability | — |
| 59 | Corrects rows 1, 19, 34, 35 and 43 after the changes of 2026-12-22. Row 1: fixed, `swap_in` in `rotate.rs`. Row 34: fixed, 4.5:1 or better on opaque grounds, held by a test. Row 19: handled but for row 56. Rows 35 and 43: the Settings switch and button have a role and a focus border, and a name where the caller gives one | these rows read as open | Narrator and a window are still to be tried; no live region was added | with row 57 | ui-ux-designer | — |
| 60 | Corrects rows 46, 47 and 56 after the later changes of 2026-12-22. Row 46: fixed, a change noticed during the first load is remembered and the folder read once more (`soft_reload_for_change`, `folder_view.rs`). Row 47: built, SPEC-0005, still `draft`. Row 56: list rows now grow with the text (`theme::text_row`); the Cards layout and some panels do not, and the other gaps of row 56 stay | these rows read as open or wider than they are | none of it was seen on a window | with row 57, which now covers SPEC-0001 to SPEC-0005 | tester | — |
| 61 | Narrows row 48. A path over 260 characters was deleted for good by the engine's recycle while it reported success; it no longer reaches the engine, and what our own way cannot put in the bin stays, with the cause. Open: the shell engine cannot copy a tree with long paths inside; other operations and views were not all tried | data loss fixed, the rest of long-path behaviour is not covered | the own engine takes long paths | a synthetic deep tree, per operation, with and without `LongPathsEnabled` | tester | — |
| 62 | Finish the names ending in a dot or a space? Copy, move, delete, restore and upload now act on the item chosen. Still by the plain path, so on the sibling: `flatten` (`crates/rf-app/src/ops.rs`), `delete_one` (`crates/rf-win/src/desktop/shared_delete.rs`, elevated), the facts in the question of `plan_upload` (`status_center.rs`), `CF_HDROP` for other programs, thumbnails and preview | `delete_one` deletes the wrong item with administrator rights | defects; from reading the code | `delete_one` first: `wide::as_written`, with a test on a sibling pair | implementer | — |
| 63 | Does `rf-app` still build for Linux? `rf-linux` has no `NotRecycled` or `NotBinned`, which `crates/rf-app/src/shellless.rs` names | the Linux build may fail | not checked: no Linux build was run | add the twins, then the Linux app check of the verification runbook | implementer | — |
| 64 | Review the newest data-loss fixes (long paths, names ending in a dot or a space)? They had no independent review | they change delete, copy, move and upload, where a mistake loses files | tests only | a `reviewer` pass on `fileops.rs`, `wide.rs`, `fastcopy.rs`, `fastdelete.rs`, `fastrecycle.rs`, `recycle.rs`, `remote.rs` | reviewer | — |
| 65 | Answers row 58 in part: no difference was seen between `2f98b869` and the changed tree in start time, load CPU, idle CPU, memory or threads (verification runbook, "Performance"). Not covered: scrolling, large copies, the Dock | the directive asks for speed; the claim that holds is "no slower in this run", not "faster" | the display may have been off or locked, so drawing cost may be missing | repeat it with the display on and unlocked | reliability | — |
| 66 | Who signs SPEC-0001 for security? The signature is still open. The owner kept the current `cmd` checks on 2026-12-22, which settles the rule, not the signature | the spec cannot leave `draft` without it | open | a `security` pass on the last fixes, against the rule the owner chose | security | — |
| 67 | Corrects rows 62, 63 and 64. Row 62: fixed in `flatten`, `delete_one` and `plan_upload`; the helper `rf-elevate` had the same defect and is fixed too (`HELPER_VERSION` 9). `CF_HDROP`, thumbnails and preview still read the sibling. Row 63: `rf-linux` has the twins, and `cargo check` of `rf-app` for the Linux target finished on this PC with stand-in C tools; no real Linux build was run. Row 64: a review of those fixes ran on 2026-12-22 and led to the FTP, upload and flatten fixes | these rows read as open | the rest of row 62 shows or hands over the wrong item but deletes nothing here | give other programs and the thumbnail code a path that names the item, or refuse it | implementer | — |
| 68 | Should an SFTP cut delete only what came down, as FTP does? It deletes the folder with what it holds at paste time. On both protocols a file changed on the server after the download is deleted too | files added or changed on the server are lost | defects; from reading the code | fill `arrived` for SFTP; compare size and date again before the delete | implementer | — |
| 69 | `x.` and `x` inside one uploaded folder land on one file on a Windows FTP server | one of the two is lost there, and a move then removes both here | defect; from reading the code, no Windows server tried | check names per folder in `upload_tree` | implementer | — |
| 70 | `delete_once_moved` takes temp copies that are gone as pasted; `ftp::download` (open a file) may give a truncated copy | a cleaned temp folder deletes the originals; a cut-off file opens as if whole | defects; from reading the code | tell a paste from a removal; use the checked read of `ftp.rs` `get` | implementer | — |
| 71 | Review the FTP, flatten and elevated delete fixes? They had no independent review | they delete on servers and with administrator rights | tests only | a `reviewer` and `security` pass on `ftp.rs`, `remote.rs`, `status_center.rs` `plan_upload`, `ops.rs` `flatten`, `shared_delete.rs`, `crates/rf-elevate/src/win.rs` | reviewer | — |
| 72 | An empty folder that cannot be made on the server counts as uploaded, on FTP and SFTP: the error is only logged | a move then deletes the empty local folder | defect; from reading the code | in `upload_tree_as` and `put_tree`, check that the folder is there when making it fails | implementer | — |
| 73 | Corrects row 71 and row 50. Row 71: a security and data review ran on 2026-12-22 and led to the upload and `%CD%` fixes, which were re-checked. Row 50: decided, Windows' classic menu is the default. Open: should a settings file that an older version saved whole, with `always_classic = false`, be moved to the new default? | such a user keeps the app's menu without having chosen it | keeps it | owner decision | owner | — |
| 74 | Review the last three fixes (conflict and prompt dialogs outside the desktop's key context, held Enter, network working folder refused for cmd)? Extends row 66: SPEC-0001's security signature stays open until the network-folder fix is re-checked | they came after the last independent pass | tests only | a `security` re-check of CMD_WORKING_FOLDER, then sign or withhold; a `reviewer` pass on `conflict_dialog.rs` and `shell/desktop/view.rs` | security | — |
| 75 | A `bash -c` text with `$PWD` outside quotes splits a start folder whose name has a space; the start-folder check covers cmd only | a command may act on another folder | a limit, not a decision | refuse it as for cmd, or name it in SPEC-0001 §11 | owner | — |
| 76 | Does Liquid UI 2.0 look right? The nine increments are in the tree and proven by calculation only; every "Look" check of `design/liquid-ui-2.md` is owed, no spec covers them, and its three owner questions are open | legibility, smoothness and looks are unproven | the assumptions written there | the "Look" checks on Windows 10 and 11 (the request for access to the screen is unanswered, and nothing ran on Windows 11) | ui-ux-designer | — |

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
Try the merged build in a window, then decide on the Dock's taskbar recovery defect and the Unblock path finding.

## 15. Changelog
- 2026-12-21: Opened by growth. Evidence, gaps, 20 unreproduced findings, five owner or backlog questions, spec candidates (§16) and one proposed increment.
- 2026-12-21: Growth's librarian pass added rows 26 to 41 of §12 from the correction log. Rows 36 and 41 correct rows 17, 11 and 12; the older rows stay as written.
- 2026-12-21: Growth validation (Phase 6, fix round 1) added rows 42 to 45 of §12. Row 42 corrects row 31, row 43 corrects row 35, row 44 narrows row 27, and row 45 is a new gap. The older rows stay as written. The phase line in §0 was brought up to date.
- 2026-12-21 first growth delivered: see `docs/graph/changelog.md`, "Delivery — First growth of the knowledge graph — 2026-12-21".
- 2026-12-22: The close-out of the Explorer replacement directive (waves 1 to 3) added rows 46 to 59 of §12. Row 51 extends row 4; row 59 corrects rows 1, 19, 34, 35 and 43. The older rows stay as written.
- 2026-12-22: Owner's decision on the `cmd` argument guard: keep the current checks (§14, SPEC-0001 §12).
- 2026-12-22: The second close-out added rows 60 to 66 of §12. Row 60 corrects rows 46, 47 and 56, row 61 narrows row 48, row 65 answers row 58 in part. The older rows stay as written. §14 was brought up to date.
- 2026-12-22: The third close-out added rows 67 to 71 of §12. Row 67 corrects rows 62, 63 and 64; the older rows stay as written. SPEC-0001's security signature (row 66) is still open. §14 was brought up to date.
- 2026-12-22: The classic Windows menu is now the default when the user never chose, and carries the app's rows and custom commands (corrects §12 row 50). Review findings (rows matched by translated text, nested menu, hidden rows) fixed. Settings files saved whole by an older version hold `always_classic = false` and keep the app's menu: a migration is the owner's call. Not seen on a real window (access request unanswered).
- 2026-12-22: The fourth close-out added rows 72 to 76 of §12 (Liquid UI 2.0, upload checks, start-folder and network-folder rules, dialog keys). Row 73 corrects rows 50 and 71, row 74 extends row 66; the older rows stay as written. §14 was brought up to date.
- 2026-12-22: §12 rows 72 (empty folder) and 75 (`bash` `$PWD`, plus `source`/`.`/`alias` and comment cases) fixed. SPEC-0001's security signature waits on one owner decision: `find "$PWD" ... | xargs rm` splits a folder name with a space; accept as a limit in §11, or refuse `xargs` without `-0` there. Final tree: 7019 passed, the 4 baseline failures and the flaky recycle test; release build passes.
- 2026-12-22: Owner accepted the `xargs` case as a limit; SPEC-0001 security signature ticked (spec stays `draft`: product and tester unsigned).
- 2026-12-23: First look at the release build in a real window (test copy, Windows 10, dark theme). Seen: file list and Settings render; with new settings the classic Windows menu opens on right click (`always_classic = true`) with the app's rows; its Rename starts the in-app rename box; a custom command with a `txt` condition stands in its own submenu; a settings file saved by the earlier build keeps `always_classic = false`. Found: Settings' page list and search results are not exposed to accessibility. Not seen: the Left Dock (turning the Dock on changes the owner's taskbar), Retry, larger text, glass material, Delete from the menu, running the custom command.
- 2026-12-23: Real window: the app's text size at 125% keeps list, toolbar and sidebar unclipped (Windows text size not tried). A glass window cannot be captured by the screen tools on Windows 10, so the glass look needs the owner's eyes. Retry and Delete from the menu need a delete pressed on a test file, not done without the owner's yes; the Left Dock needs the Dock turned on.
- 2026-12-23: Real window: menu Delete sends the file to the Recycle Bin; a locked file gets the In use window; after Skip the Status Center row has Try again. UNEXPLAINED, do not close as fine: after pressing Try again the unselected third test file `ccc-throwaway.txt` was recycled 5.4 s after `bbb` (22:39:52.570 vs 22:39:47.204, `$I` records), a separate operation; no delete was issued for it by the session, the pointer had been moved by someone else, and no confirmation was seen for the retry (SPEC-0005 D3 says it always asks). Reproduce with nobody touching the machine. Also: the single-item skip message says 'the rest was deleted'. The Left Dock was not tried: the taskbar was already hidden, probably by the owner's installed copy.
- 2026-12-23: Closes the previous entry's open point: the owner says the input around 22:39 was theirs, so the recycle of `ccc` is not a defect. Try again's confirmation question was therefore not observed either way. Still open: the single-item skip message says 'the rest was deleted'.
- 2026-12-23: Left Dock seen on the owner's screen (test copy): 68 px reserved on the left, three islands, the middle one centred, watchdog armed (its picture cannot be captured, glass). DEFECT: killing the `--dock` process left Windows' taskbar on auto-hide and the 68 px strip reserved; the watchdog logged a restore but the saved value in `taskbar-autohide-before` was not applied. Restored by hand to the saved value. A clean switch-off was not tried. Upstream `gelenmedya/rustyfiles` main is 348 commits ahead (399da08f), 42 files overlap with the uncommitted work; not merged.
- 2026-12-23: Upstream main (399da08f) merged into branch `explorer-replacement`; 7107 tests passed, 5 rf-win failures (four also on clean upstream, one intermittent), release and Linux check pass. Open: the replaced desktop now follows the classic-menu default (owner may not want it); two monitors can show two menus (LOW); Properties' Unblock uses plain paths for dot-ended names (read, not reproduced); `libraries/gpui.md` still names the old GPUI revision; nothing from the merged build seen in a window.
- 2026-12-23: Owner tried the merged build and wants rustyfiles' own menu on right click: `always_classic` is off by default again (supersedes §12 row 73 and the earlier classic-default entry; its old-settings question is moot). The classic menu stays a Settings switch. `subsystem.windows-integration` still needs its wording corrected.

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
