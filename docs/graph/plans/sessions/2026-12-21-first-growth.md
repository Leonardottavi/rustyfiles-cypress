# Session record: 2026-12-21, first growth

First growth of CYPRESS 12.0.0 into this repository (`protocol.grow`). Baseline commit `7be89bf9`.

## Owner rules

### 1. Growth answers (2026-12-21)

> "TEST_GLOBS: the recommended set: crates/*/tests/**/*.rs, crates/*/src/**/tests.rs, crates/*/src/**/*_tests.rs. Inline #[cfg(test)] modules, macOS SelfTest.swift and fuzz/ stay out. Model map: declined, leave it unfilled. Billing: subscription. The cache lifetimes are the values you recommended and the question showed: lead default, workers 5m. Corpus page library-corpus/language/rust: yes, place it."

How it applies: relayed by the parent session from the owner. `docs/graph/models.md` records billing and cache lifetimes; the model map stays unfilled.

### 2. Optional corpus pages (2026-12-21)

> "Both".

How it applies: relayed by the parent session. Skill `review-rendered-ui` (adapted to this app) and tool blueprint `test-hygiene-lint` (not built) are placed.

## Corrected assumptions

- `graph-lint.py --show` needs `PYTHONIOENCODING=utf-8` on this Windows host (cp1252 crash otherwise).
- `docs/graph/source-index.py`, the code anchor and the session ledger fail on native Windows (`os.O_NOFOLLOW` and descriptor-relative calls are missing). Known seed defect; the placed scripts are not patched.
- The system scratchpad counts as system temp here; growth scratch belongs in `.cypress/growth/`.
- Seed defect, CRLF: from a Windows checkout the installer refuses a corpus skill page ("no node frontmatter") because `render` reads raw bytes. Worked around with an LF `git archive` of the same seed commit (b07fad9) in `.cypress/growth/seed-lf/`; that install rewrote the seed files with LF endings, content unchanged.
- Seed defect, CRLF: after placing a page, the installer wrote literal carriage returns into `.cypress/seed.json` (a bogus `files` key on the Rust entry), leaving invalid JSON. Removed with `.cypress/growth/repair-stamp.py`. Expect it on the next re-install.
- Seed limit: the router needs two non-stopword terms, so "add a new setting", "add a new dependency" and "add a theme" load nothing.
- Denied by the auto mode check ("Undermining Oversight") and left unapplied for the owner: a note in `docs/graph/index.md` about those three task lines, "installer, a new dependency" on its release row, and `subsystem.app-features` as a peer of `subsystem.build-release`.

## Harness memories to migrate

| Entry | Gist | Likely home |
|---|---|---|

None: the memory listing for this repository was empty at the start of growth.

## Canonize status

(Appended by the docs-librarian at close-out.)

Close-out by docs-librarian, spawn `canonize-growth`, 2026-12-21.

- Owner rules 1 → `docs/graph/spec-lint.py` (`TEST_GLOBS`), `docs/graph/models.md` (billing, cache lifetimes, unfilled map), `docs/graph/libraries/rust.md`; the declined map is named in `changelog.md`. Facts about this plant, not standing working rules, so no `crosscut.operator` node.
- Owner rules 2 → `docs/graph/skills/review-rendered-ui.md`, `docs/graph/tools/test-hygiene-lint.md` with its `tools/index.md` row (blueprint, not built). No `crosscut.operator` node, same reason.
- Corrected assumptions 1 (`--show` encoding) → `runbooks/local-development.md`, "CYPRESS tools on Windows"; harvest row H-2.
- Corrected assumptions 2 (source index, code anchor, session ledger) → same section; harvest row H-1.
- Corrected assumptions 3 (scratchpad is system temp) → not placed: kernel §4 (`CLAUDE.md`, "Boundaries") already owns the rule.
- Corrected assumptions 4 (installer refuses a CRLF skill page) → same section; harvest row H-3. Correction to the item: the re-install did not leave every seed file with LF; `graph-lint.py`, `grill-lint.py` and `spec-lint.py` are still CRLF in the working copy (LF in git).
- Corrected assumptions 5 (carriage returns in `seed.json`) → same section; harvest row H-4.
- Corrected assumptions 6 (two-term router) → same section; harvest row H-6.
- Corrected assumptions 7 (denied routing edit) → `changelog.md`, "Decisions for you", item 2. Not applied.
- Harness memories: none listed, nothing to migrate.
- retirable harness entries: none
- code-anchor: .cypress/ is unusable (no descriptor-relative file calls on this platform); nothing written
