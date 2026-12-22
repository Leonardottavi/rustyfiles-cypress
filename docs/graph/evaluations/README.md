# Evaluations

None. The product has no AI behaviour to evaluate; the search is recorded in
`prompts/README.md`. Owner: `root`.

No evaluation suite, dataset or result history was found by the growth survey of
`crates/`, `fuzz/`, `tools/`, `scripts/`, `macos/` and `.github/` on 2026-12-21.
Quality checks that do exist are ordinary tests, fuzzing and proofs
(`runbooks/verification.md`); the JPEG XL encoder's quality metric is one of
those tests (`crates/rf-jxl/tests/roundtrip.rs`).

If a model-backed feature arrives, add `evaluation-plan.md` with its metrics and
regression gate before the feature ships.
