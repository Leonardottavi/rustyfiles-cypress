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
