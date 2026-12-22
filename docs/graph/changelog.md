<!-- Project changelog. Append a section per delivery. -->

# Delivery — First growth of the knowledge graph — 2026-12-21

`docs/graph/` now describes rustyfiles: what each part does, where its code is, which rules it
must keep, and what is still unknown. It was written by reading the source and the upstream
documentation. Nothing was built, run or changed in the application, so the findings below still
need to be reproduced.

- Start at [index.md](index.md). Findings and open questions are in [plans/grill.md](plans/grill.md) §12.
- There are no specs yet; the plan lists 26 behaviours that deserve one (§16). `prompts/` and
  `evaluations/` are empty because the app has no AI feature. There is no legal corpus, by your choice.
- Roles: no role was adapted. What the implementer, reviewer and product roles need here is in the
  shared rules of `AGENTS.md`. Security and legal wait on your answers in §12, rows 22 and 23. What the
  interface designer needs is in `design/`.
- You declined the model map on 2026-12-21, so every agent runs on its caller's model.

## Do not publish this yet

`plans/grill.md` and several pages describe possible security weaknesses that have not been reported
to the upstream project. `SECURITY.md` asks for private reports, through GitHub's private advisories.
Do not push these commits to a public repository or put them in a pull request; if `origin` is public,
pushing there publishes them. Upstream's `AGENTS.md` also keeps plans, notes and tool settings out of
pull requests.

## Unknown

`rustyfiles-web`, the project's own web service, publishes no API documentation. Its page,
[api/web-endpoints.md](api/web-endpoints.md), is read from the app's client code, so it shows what the
app expects and cannot show what the service promises. This waits on published documentation, or on a
confirmation of that page, from you or the upstream maintainers.

## Decisions for you

Answer by number.

1. **Ratify ADRs 0001 to 0009?** They record choices upstream had already made, with the reasons its
   commits and comments give ([decisions/](decisions/README.md)). Recommended: ratify them as records.
   That does not approve the two departures in item 5.
2. **Apply or drop the denied routing edit?** The automatic permission check refused it. It would add a
   note to `index.md` about three short task lines that load nothing, add "installer, a new dependency"
   to its release row, and make `subsystem.app-features` a neighbour of `subsystem.build-release`.
   Recommended: drop it. The index already has a row for settings, themes and dependencies, and the
   limit is now described in [runbooks/local-development.md](runbooks/local-development.md).
3. **Delete the raw GDPR text?** The file is
   `docs/graph/sources/raw/user-data-transmission-gdpr-2016-679-en-2026-12-21.html` (about 800 KB).
   Recommended: yes. It is background only, its terms for redistribution were not confirmed, and the
   summary and the official address stay. The summary's `raw:` line then has to say why there is no copy.
4. **Fix the picture rotation that may lose a file?** When Windows fails to replace the original,
   `crates/rf-win/src/rotate.rs` deletes the finished copy, and Microsoft documents a case where that
   copy is the only one left (plan §9). Recommended: approve it as the first change. It is small and
   easy to revert, and a test comes first.
5. **Approve two departures from Microsoft's documented ways?** No approval is recorded for either.
   - rustyfiles writes the `Winlogon\Shell` value itself, where Microsoft documents Shell Launcher.
   - It replaces the Open/Save dialog of other programs, which no Microsoft page we read covers.

   Recommended: approve both. They are part of the stated goal of replacing Explorer, stay off until the
   user agrees, and have a way back. Please give the reason for the first; none is recorded.
6. **Correct `PRIVACY.md`?** (§12, rows 8 and 38) It leaves out several connections the app makes.
   Recommended: yes, in your wording. The list is in
   [legal/user-data-transmission.md](legal/user-data-transmission.md).
7. **Do the SignPath Foundation terms fit the changed Velopack copy and the published texts?** (row 18)
   No recommendation: someone has to read the terms.
8. **May CYPRESS files ever go upstream?** (row 21) Recommended: no, as `AGENTS.md` says.
9. **Is a program already running as the user a threat we defend against?** (row 22) `SECURITY.md` says
   no, while the administrator helper assumes yes. Recommended: no for the app, yes for the helper,
   because the helper has rights such a program lacks.
10. **Which jurisdiction governs the project?** (row 23) No recommendation. The legal pages cannot be
    scoped without it.
11. **Correct the README and the code comment that say right-to-left layout is not mirrored?** (row 39)
    The code does mirror it, except in the Dock. Recommended: look at a window in Arabic, then correct both.
12. **Should a release need passing tests and a signature?** (row 16) Today a `v*` tag publishes without
    either check. Recommended: yes, for both.

13. **Ratify the description of local state files?** `data/local-state-files.md` is marked
    `status: open` because it was read from source and nobody has confirmed it. Recommended: confirm it
    after one look at the real settings folder.

## Blockers and limits

- The readiness check passes (`graft-ready.py`, exit 0), run through a small launcher that points `bash`
  at Git Bash: on Windows the tool otherwise starts WSL's bash, which cannot open the seed's script. It
  also needs the three engine scripts with LF line endings and the other seed files with CRLF.
- On Windows the code search index, the code anchor and the session ledger do not work. Agents search the
  code instead, and a new session is not told what changed since this graph was written.
- The router needs two telling words, so "add a new setting", "add a new dependency" and "add a theme"
  load nothing.
- Installing from a seed checkout with Windows line endings fails for skill pages and can leave
  `.cypress/seed.json` invalid. It was repaired by hand this time; expect it at the next install.
- The seed's check for worthless tests cannot read Rust, so its pass says nothing here.

These are defects of the seed. They are described in
[runbooks/local-development.md](runbooks/local-development.md) and
[runbooks/verification.md](runbooks/verification.md), and listed in
[plans/harvest-candidates.md](plans/harvest-candidates.md) for the day you choose to send lessons back.

## Files changed

Only `docs/graph/`, `.cypress/coverage.json`, `.cypress/seed.json` carry growth's work, in
checkpoint commits after the baseline `7be89bf9` (which holds the seed and a `.gitignore` entry); `git log --name-status 7be89bf9..HEAD` lists every path.
No application code, manifest, CI file or test changed. Nothing was pushed.

## Routing attribution

29 spawns, all named by a `protocol.grow` phase: 9 `growth-scout`, 6 `research-scout`, 9 authors
(`architect`, `docs-librarian`, `ui-ux-designer`, `reliability`), a `docs-librarian` rebalance, 2 `reviewer`
validators, 2 `docs-librarian` fix rounds, 1 `reviewer` revalidation and the `docs-librarian` close-out.
`python3 docs/graph/brief.py --log` prints each one with its route.

## Gates run

| Gate | Command or judge | Result |
|---|---|---|
| coverage, grounding, plant needs | `growth-audit.py . <seed>` | exit 0; one named unknown, one declined need |
| graph integrity | `graph-lint.py` | pass, warnings on generic trigger words |
| status | `status-register.py --strict-unknown` | pass |
| roster, plan | `agent-lint.py --lint`, `grill-lint.py` | pass |
| no scaffold | `graft-audit.py . <seed> --unfilled` | pass |
| prose | `prose-lint.py --file` | pass on authored pages; 12 raw source snapshots fail on their own wording |
| routing, false premise, links, spec wiring, executed, circular absence, librarian, disclosure | validator and revalidator | pass after the fix round; three short task lines load nothing |
| composition, not-rationale, normative practices, fact spot-audit | reviewer and revalidator | pass after the fix round |
| write scope | `git log --name-status` | pass |
| harness homes | `install.sh claude-code --check` | pass |
| view drift | tool catalog | none available |
| agnosticism | not run | nothing authored is meant to travel |
| readiness | `graft-ready.py . <seed>` through the launcher above | exit 0 |
| application build and tests | not run | absent: growth runs none |

## Known limitations

- Findings come from reading code. None was reproduced.
- The adapted `review-rendered-ui` skill has not been run. `test-hygiene-lint` is a blueprint, not a tool.
- `rarchive` and `hadris-*` parse untrusted files and have no library page (plan §12, row 45).

## Session metrics

- Tier: T3 (reclassified: none)
- Spawns: 29 (architect×1 authoring/high, docs-librarian×3 authoring/high, docs-librarian×5 authoring/medium, growth-scout×9 investigation/medium, reliability×1 authoring/medium, research-scout×6 investigation/medium, reviewer×3 authoring/high, ui-ux-designer×1 authoring/medium)
- Route bands: grow phases×29 HIGH×0 MEDIUM×0 LOW×0 — overrides: none
- Retries: not recorded: not tracked during the run
- Gates: all listed above run; readiness, coverage, prose, scaffold and routing failed first, then passed or were accepted
- Full-suite runs: 0 (0 red), growth runs no application test
- Serial waits: 8 (inferred from composition times, not handback order: issue groups, a gap over 60 s between compositions: scout-app-ui scout-app-features scout-windows-integration scout-process-boundaries scout-core-data scout-media scout-cross-platform scout-build-release-deps scout-governance then research-languages research-ui research-windows research-delivery research-network research-files then author-topology author-core author-expert-platform author-expert-deps author-design author-ops author-legal-plans then librarian-rebalance then validator-growth-1 reviewer-growth-1 then fix1-growth then reval1-growth then fix2-growth then canonize-growth)
- Overflow notes: none
- Quality: validation raised 3 major findings from the reviewer's content pass and 5 from the validator, fixed in two rounds; no mutation pass
- Tokens: not recorded: no spawn has a record in the token ledger

## Recommended next step

T2: approve decision 4, so the picture rotation fix starts with a failing test. Start it in a new session.

# Why-record — Explorer replacement directive, defect fixes — 2026-12-22

Uncommitted work on top of `2f98b869`. Each line reads defect → cause → fix → check. "Test" is a unit
test; none of these was seen on a real window. The new features (custom right-click commands, the Dock on
the left, the Dock by keyboard, recovery after a crash) have their reasons in SPEC-0001 to SPEC-0004, which
are all `draft`.

**Files and data**

- Deleting a mixed selection removed local files for good, or sent network files to a bin that cannot hold
  them → the first item decided for all → `plan_delete` in `ops.rs` sorts each item by its own place, off
  the interface thread → test `each_deleted_item_goes_by_its_own_place_and_not_by_the_first_ones`.
- A failed picture rotation could delete the only copy → the temporary file was removed on any error,
  although Windows can fail with the original already gone → `swap_in` in `rotate.rs` looks for the original
  first → test `a_swap_that_lost_the_original_puts_the_turned_picture_in_its_place`.

**The file list** (`folder_view.rs`)

- A refresh that failed showed an empty or cut folder, and a network error moved the tab up → a partial
  answer replaced the list, and the error was judged by its words → the old list stays with the reason under
  it, and only a folder that is gone moves the tab → tests `a_failed_reload_never_replaces_the_list`,
  `only_a_folder_that_is_gone_moves_the_tab_up`.
- Back, forward and jump hid files in the folder reached → the typed filter was kept → `load_unfiltered`
  clears it and the search box follows → no test named here; read in the code.
- A folder that kept changing never showed anything new → each change notice started the refresh again → the
  running one finishes, then one more follows (`soft_reload_for_change`) → read in the code.
- An unlocked drive's old BitLocker error came back → an answer that arrived late was used for a tab that had
  moved on → only a tab that still shows that error is read again → read in the code.
- Large folders froze the window while loading → every group of entries sorted the whole list again on the
  interface thread → `stream_step` rebuilds when the count has doubled, or after a wait → tests
  `a_streaming_folder_is_not_sorted_again_for_every_group`,
  `what_a_slow_search_found_does_not_wait_for_the_count_to_double`.

**Security**

- A file name could run as a command when files were dropped on a desktop shortcut to cmd or PowerShell →
  the desktop started programs by its own code, without the guard of the file list → it uses
  `program_launch::start` too, and that guard now also sees shells started by another program, open quotes
  and carets → tests in `program_launch.rs`, among them
  `a_shell_named_in_the_shortcuts_arguments_is_guarded_too`. What it cannot see is in
  `crosscut.trust-boundaries`, "Launch guard".

**Interface**

- Windows' contrast theme and text size had no effect → they were never read → `theme.rs` and `sysparams.rs`
  read and follow them → tests `a_contrast_theme_is_opaque_and_readable_in_every_state`,
  `text_size_is_the_usual_without_a_value_and_stays_in_windows_range`. Gaps: plan §12, row 56.
- The faintest text was too pale to read → its opacity gave 3.3:1 on light → raised to at least 4.5:1 → test
  `the_faintest_text_reads_on_the_window_on_cards_and_on_a_hovered_row`.
- Settings switches and buttons said nothing to a screen reader and showed no focus → no role, name or focus
  border was set → all three are set → read in the code, not tried with Narrator.
- The auto-hide texts spoke only of the bottom edge → written before the Dock had other edges → reworded.

**What was measured.** One smoke start of the release build, on a folder of 200 files: 0.27 s of CPU time over
30 idle seconds and 67 MB of private memory. Nothing was measured before the change, so there is no claim
that the program became faster or lighter. Open points: plan §12, rows 46 to 59.

## Later the same day: long paths, names ending in a dot or a space, retry, rows

This part continues the why-record above. It corrects two statements there: a comparison was measured
afterwards (last line below), and SPEC-0005 joined the drafts.

- A delete to the bin removed an item for good and reported success → the shell engine announces a path over
  260 characters as recycled and then deletes it → such items never reach the engine; our own rename takes
  them, or they stay with the cause (`kept_from_engine`, `NotRecycled`) → tests in `fileops.rs` around
  `recycle_long`.
- Choosing `data.` acted on its sibling `data` in delete, copy, move and FTP upload → Windows drops a dot or a
  space at the end of a name in a plain path → `wide::reads_as_another` finds such paths and
  `wide::as_written` reaches the right item → tests `an_item_windows_reads_as_another_is_copied_and_moved_itself`
  (`fastcopy.rs`), `an_item_windows_reads_as_another_is_deleted_for_good_and_the_other_stays` (`fileops.rs`),
  `an_item_whose_name_ends_in_a_dot_is_restored_as_written` (`recycle.rs`).
- A file made while a folder first loaded stayed missing until F5 → the change notice was dropped during the
  load → it is remembered and the folder is read once more (`soft_reload_for_change`) → read in the code.
- Names were cut off at large text sizes → rows had a fixed height → `theme::text_row` lets a row grow with its
  text → test `a_row_has_room_for_its_text_at_every_text_size`. The Cards layout and some panels do not grow.
- A failed operation could only be redone by hand → "Try again" on its card → SPEC-0005, draft.

The two data-loss fixes have had no independent review. Final run: 6982 passed, 4 failed as in the baseline,
87 ignored. The first before and after measurement shows no difference; its numbers and limits are in the
verification runbook, "Performance". Open points: plan §12, rows 60 to 66.

## Last fixes of the day: FTP, uploads, flatten, elevated delete

This part corrects the paragraph above: the earlier fixes were reviewed afterwards, and the review led to most of
these. The 6982 run is from before them; the final numbers are in the verification runbook once the session fills them in.

- Cutting from an FTP server could delete files that never arrived → skipped names were not reported, and Windows
  calls a download the server broke off a success → the bytes are counted, and only what came down is deleted →
  tests `a_file_broken_off_half_way_has_not_come_down` and `a_cut_deletes_only_what_came_down` (`ftp.rs`).
- Two uploaded files of the same name overwrote each other on the server → the plan did not check its own names →
  the second gets a free name (`plan_upload`). On FTP, uploading `x.` over `x` now asks → test in `remote.rs`.
- "Flatten folder" could move the wrong file or replace a broken link → it used plain paths and `exists` → it takes
  names as written and never replaces → tests `flattening_moves_the_very_files_whose_names_end_in_a_dot` and
  `flattening_keeps_links_whose_target_is_gone` (`ops.rs`).
- Deleting `x.` from the shared desktop deleted `x`, with administrator rights → plain paths again → both helpers
  take the name as written, and the installed helper asks to be updated (version 9) → test
  `an_item_whose_name_ends_in_a_dot_or_space_is_deleted_and_its_neighbour_stays` (`rf-elevate/src/win.rs`).

These fixes have had no independent review. Open points: plan §12, rows 67 to 71.

## After the review: uploads, command folders, dialogs, Liquid UI

This part corrects the last line above: the FTP, flatten and elevated delete fixes were reviewed, and the review led
to the first two fixes here.

- Moving a file to an FTP server could delete it here although the server had cut it off → Windows calls such an
  upload a success → the server's reply and the file's size there are checked → test
  `an_upload_the_server_did_not_take_whole_is_an_error` (`ftp.rs`). Names the server would get as another are refused,
  on FTP and SFTP.
- The name of the folder a command starts in could run as a command through `%CD%` → only file paths were checked →
  that name is checked too → test `cmd_does_not_run_the_name_of_the_folder_it_starts_in` (`program_launch.rs`).
- A `cmd` or batch command in a network folder ran in `C:\Windows` → `cmd` cannot start there and says nothing → it is
  refused with a notice → test `cmd_is_not_started_in_a_folder_it_leaves_for_windows_own` (`program_launch.rs`).
- Keys pressed in a dialog on the desktop acted on the icons behind it, and a held Enter could answer "Replace" → the
  dialog was drawn inside the desktop's key context, and the repeat was not told apart → it stands outside, and a held
  Enter is ignored.
- Liquid UI 2.0: text over glass gets a denser veil when the picture behind needs it, focus shows as one ring, and
  dialogs, warnings and disabled controls share their looks. State of each step:
  [design/liquid-ui-2.md](design/liquid-ui-2.md).

Nobody has looked at any of this on a real window, and nothing ran on Windows 11. The network-folder and dialog fixes
have had no independent review, and SPEC-0001 has no security signature. Open points: plan §12, rows 72 to 76.
