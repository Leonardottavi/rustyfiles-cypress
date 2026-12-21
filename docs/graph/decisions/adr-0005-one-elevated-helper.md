---
status: accepted
status_date: 2026-12-05
---

# ADR-0005: one-elevated-helper

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-12-05 (commit `d81f2b51`)

## Context

A few features need administrator rights: reading a drive's file table, editing shared shortcuts,
deleting shared desktop items, ejecting some USB drives. The app is installed in a folder that every
program of the user can write to.

## Decision

One switch, off by default, installs one small helper: a single administrator prompt copies it to Program
Files and registers a scheduled task that runs only that copy, and the app talks to it over a pipe with a
fixed list of narrow requests.

## Consequences

- One prompt instead of one per action. In exchange, every program of the user can reach the pipe, so
  the checks belong in the helper (`crosscut.trust-boundaries`, elevation rules).
- An app update does not update the helper. `HELPER_VERSION` tells the app when to offer the install
  again.
- Dependencies stay at `windows` and `rayon`; the file-table reader is shared by path, not by linking
  `rf-win`.
- Check that would fail on a silent reversal: tests in `crates/rf-elevate/src/lib.rs`,
  `the_task_runs_the_program_files_copy_with_serve_for_that_user_only` and
  `a_request_is_taken_only_when_known_exactly`. Read by name, not run.

## Alternatives considered

- **Running the task from the app's own folder:** rejected because any program of the user could replace
  the file and become administrator (`rf-elevate/src/lib.rs:1-15`).
- Others: not recorded.

## Reversibility

`expensive` (assessed here): helpers and tasks already installed must be removed with administrator
rights on each PC.

## References

- `crates/rf-elevate/src/lib.rs`, `crates/rf-elevate/Cargo.toml`, `crates/rf-app/src/admin_helper.rs`
