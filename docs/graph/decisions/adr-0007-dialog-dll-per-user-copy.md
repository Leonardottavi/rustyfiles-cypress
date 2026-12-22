---
status: accepted
status_date: 2026-11-08
---

# ADR-0007: dialog-dll-per-user-copy

## Status

See frontmatter. Decided upstream; recorded from source on 2026-12-21, not yet ratified by this plant's owner.

## Date

2026-11-08 (commit `fd7c02be`, the copy per build); the dialog itself the same day (`17060e16`)

## Context

Other programs' Open and Save dialogs can open in rustyfiles through a DLL that those programs load and
keep loaded. An update cannot replace a folder that holds a loaded DLL, so with the installer came a copy for
each build outside the install folder (`fd7c02be`).

On 2026-11-18 `315d4e07` repaired a fault in that scheme: builds deleted each other's copies, the registered one
included, and every program's file dialog failed (issue 82). The registered copy is no longer deleted, and copying,
registering and cleaning up run under one lock.

## Decision

Register the dialog classes per user, on a copy of the DLL in
`%LOCALAPPDATA%\rustyfiles\dialog\<build>\`, wrap Windows' real dialog and fall back to it whenever the
picker cannot be reached.

## Consequences

- No administrator rights. Programs that run as administrator, and 32-bit ones, keep Windows' dialog.
- Old copies stay in use until their host program closes, so the pick protocol must accept older DLLs.
- At start the app points the registration at its own build, and removes one whose DLL is gone.
- The registered DLL lies in a folder the user's programs can write to. This matches the per-user scope;
  no security review of it is recorded.
- Check that would fail on a silent reversal: none was confirmed in this pass.

## Alternatives considered

- **Registering the DLL in the install folder:** rejected because a loaded DLL blocks the update.
- Others, a machine-wide registration included: not recorded.

## Reversibility

`reversible` (assessed here): the registration is two per-user keys. Copies already loaded live until
their hosts close.

## References

- `crates/rf-dialog/src/lib.rs`, `crates/rf-win/src/dialog_reg.rs`, `crates/rf-app/src/lib.rs`
  (`dialog_registration`)
