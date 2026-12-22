# Incident response

What to do when a published rustyfiles harms users. The source holds no incident
procedure except `SECURITY.md`; the facts below were read from the tree on
2026-12-21. The general rules are in `method.incident-posture`.

## First five checks

1. Which version, which Windows, and where was it downloaded? A copy from a
   look-alike site is not ours (`README.md`, "Install").
2. Is it private? A security problem goes to a GitHub private advisory, not an
   issue (`SECURITY.md`).
3. What changed: the last release, or a recent commit to `addons.json` or
   `themes.json`, which reaches users without a release?
4. The log that covers the failing part (`operations.md`, "Log files").
5. Did the release itself go wrong: each job of the `Release` run, and whether
   the signing steps were skipped (`release.md`)?

## Who

- Upstream maintainer: `@gelenmedya` (`.github/CODEOWNERS`). Only upstream can
  publish what installed copies update to.
- On-call, a second contact, and an escalation path: not recorded.

## What shapes an incident here

- **It starts when someone reports it.** No telemetry and no alert, so the start
  is late by an unknown time.
- **The evidence is on the user's PC and small.** The logs are capped and
  overwritten (`operations.md`). Ask for `crash.log`, `rustyfiles.log` and
  `rustyfiles.log.old` before suggesting a restart with other log settings.
- **A shell restart destroys evidence.** `shell-startup.log` and
  `shell-timing.log` are written anew.
- **Containment is slow.** There is no off switch and no downgrade
  (`rollback.md`). The way out is a newer release, which each copy takes at its
  next check, or a commit to the add-on or theme list for a problem there.
- **Failures cross into Windows.** The Open/Save DLL runs inside other programs,
  the shell guard decides what starts at sign-in, and the helper runs elevated.
  Each has its own way to fail: `subsystem.process-boundaries`.
- **Retention:** the build artifacts passed between release jobs are kept one
  day. Other GitHub retention settings are not recorded.

## The loop

1. **Give the user a way out first**, from `operations.md`, "Common failures".
   The user runs it.
2. **Keep the evidence:** version, Windows version, the log lines that matter,
   the exact file or steps. No personal paths or file names in public.
3. **Reproduce it** in a copy with its own settings (`local-development.md`).
   Until then the cause is a hypothesis.
4. **Contain with the smallest reversible action.** For an add-on or theme, a
   new commit with the previous entry, reviewed by the owner. For the program, a
   fixed release.
5. **Verify** with the gate that owns the property (`verification.md`), then with
   the person who reported it.
6. **Release** (`release.md`). For a serious fix, add the important mark to the
   notes.
7. **Close it:** the protection `test-first.known-bug` chooses, a follow-up row
   in `docs/graph/plans/grill.md`, and the durable rule through
   `protocol.canonize`. For a security report, publish the advisory once the
   fixed release is out (`SECURITY.md`).

## Records

### Incident <date> — <one-line title>
- Impact: `<who and what was affected, which versions>`
- Cause and boundary: `<...>`
- Contained by: `<action>`; recovery verified by: `<gate>`
- Follow-up: `<row, protection added>`

<!-- Append per incident. The follow-up items are the point, not the story. -->
