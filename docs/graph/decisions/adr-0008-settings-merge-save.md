---
status: accepted
status_date: 2026-11-13
---

# ADR-0008: settings-merge-save

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-11-13 (commit `f5dbeb1c`)

## Context

The main window, the dock and DirectLook are separate processes that share `settings.toml`. Each wrote its
whole copy, so a process with an older copy undid what another had just saved. This was seen in a trial.

## Decision

A save writes only the keys this process changed, merged onto the file as it is now, under a lock shared
by all processes.

## Consequences

- Keys an older build does not know survive its saves. The exception for theme appearance is in
  `subsystem.settings`, "Sharp edges"; what else going back a version means is in `runbooks/rollback.md`.
- A key removed from the code stays in users' files.
- Two processes that change the same key still end with the later one.
- The lock is given up after a wait, so a stuck process cannot block saving; that case can lose a change.
- Check that would fail on a silent reversal: tests in `crates/rf-settings/src/merge.rs`, such as
  `two_writers_changing_different_keys_both_survive` and
  `a_key_this_build_does_not_know_survives_its_save`.

## Alternatives considered

- **Writing the whole struct:** rejected because the last writer decides every key (`merge.rs` header).
- Others: not recorded.

## Reversibility

`reversible` (assessed here): the file format did not change.

## References

- `crates/rf-settings/src/merge.rs`; rule for new code: `subsystem.core-data`

Note, 2026-12-21: the rule for new code moved to `subsystem.settings` (`settings.write-rule`) when
`subsystem.core-data` was split. The decision is unchanged.

## Correction, 2026-12-21

"Consequences" calls theme appearance an exception to unknown keys surviving a save. It is not: the value stays in
the file, unless the older build changes it. The exception is about reading. An older build does not read a saved
appearance that holds a key it does not know (`subsystem.settings`, "Sharp edges"; from the merge rule, not tried).
The decision is unchanged.
