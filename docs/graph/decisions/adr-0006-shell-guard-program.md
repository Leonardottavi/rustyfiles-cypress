---
status: accepted
status_date: 2026-11-12
---

# ADR-0006: shell-guard-program

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-11-12 (commit `dcc21745`)

## Context

In shell mode Windows starts our program instead of Explorer. If that program fails, the user has no
desktop. The crate header calls the guard "the only program that can leave a user without a desktop, so
it is small and its rules are data".

## Decision

Make the program named in the `Shell` value a separate small watchdog, not `rustyfiles.exe`, with a pure
state machine that brings Explorer back when the shell host fails.

## Consequences

- The rules (`machine.rs`) are tested through fakes. Three test files run parts of `win/` against harmless child
  processes and events of their own: `tests/real_procs.rs`, `real_escape.rs` and `real_link.rs`. The parts that
  change Windows, such as the registry delete, the hotkey and the taskbar, are compiled and not run by a test.
- Dependencies stay at std and `windows`; `unwrap` is refused by a lint.
- The guard must keep working with an older or newer host, because the two meet through events, exit
  codes and a state file.
- Check that would fail on a silent reversal: the state-machine tests hold the rules. None was found for
  the size or the dependency limit.

## Alternatives considered

Not recorded.

## Reversibility

`reversible` (assessed here) while shell mode is experimental. It becomes `expensive` once many users
have the `Shell` value set, because the program it names must keep existing.

## References

- `crates/rf-shellguard/src/lib.rs`, `crates/rf-shellguard/Cargo.toml`, `docs/design/shell-host.md`

## Correction, 2026-12-21

"Consequences" says that the parts that change Windows are not run by a test. One unit test does write to the
real registry: `the_mark_is_explorers_key_for_the_session_and_it_is_there_afterwards`
(`crates/rf-shellguard/src/win/procs.rs:509`) calls `mark_startup_run`, which creates the volatile key
`Software\Microsoft\Windows\CurrentVersion\Explorer\SessionInfo\<session>\RunStuffHasBeenRun` under the
user's `HKCU`. A signed-in session normally has the key already (comment in the test), and it goes with the
session. The decision is unchanged.
