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
