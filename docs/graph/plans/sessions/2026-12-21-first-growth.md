# Session record: 2026-12-21, first growth

First growth of CYPRESS 12.0.0 into this repository (`protocol.grow`). Baseline commit `7be89bf9`.

## Owner rules

### 1. Growth answers (2026-12-21)

> "TEST_GLOBS: the recommended set: crates/*/tests/**/*.rs, crates/*/src/**/tests.rs, crates/*/src/**/*_tests.rs. Inline #[cfg(test)] modules, macOS SelfTest.swift and fuzz/ stay out. Model map: declined, leave it unfilled. Billing: subscription. The cache lifetimes are the values you recommended and the question showed: lead default, workers 5m. Corpus page library-corpus/language/rust: yes, place it."

How it applies: relayed by the parent session from the owner. `docs/graph/models.md` records billing and cache lifetimes; the model map stays unfilled.

## Corrected assumptions

- `graph-lint.py --show` needs `PYTHONIOENCODING=utf-8` on this Windows host (cp1252 crash otherwise).
- `docs/graph/source-index.py`, the code anchor and the session ledger fail on native Windows (`os.O_NOFOLLOW` and descriptor-relative calls are missing). Known seed defect; the placed scripts are not patched.
- The system scratchpad counts as system temp here; growth scratch belongs in `.cypress/growth/`.

## Harness memories to migrate

| Entry | Gist | Likely home |
|---|---|---|

None: the memory listing for this repository was empty at the start of growth.

## Canonize status

(Appended by the docs-librarian at close-out.)
