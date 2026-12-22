---
status: draft
status_date: 2026-12-22
owner: implementer
---

# SPEC-0005: Try again on a failed file operation
## 0. Metadata
- **Identifier:** SPEC-0005-retry-failed-operation · **Date:** 2026-12-22
- **Contract form:** kinds · **Trust path:** yes (data integrity: a repeated delete or overwrite) · **Sign-offs:** product [ ] · architect [ ] · tester [ ] · security [ ]

## 1. Summary
A failed copy, move, delete or extraction showed its reason and nothing else. Its card now has **Try again**, which runs what is left of it.

## 2. Scope and decisions
- **In:** copy and move (also out of an archive, to a server, and a resumed one), delete, extraction of an archive.
- **Out:** cancelled operations; copying into an archive; deletes inside an archive, on a server or on a phone; pasting another program's virtual files; compressing, converting, git. Nothing is kept over a restart.
- **D1** The worker works out what is left as the run ends, not when the button is pressed: a new item that took a deleted one's name meanwhile is never touched.
- **D2** Known as done: a copied file (not a folder, whose inside may be incomplete) that the engine reported and whose copy is there, unless copies are checked after writing; a moved item that is gone from its old place; a deleted item that is gone or that the engine reported. An item on a drive that does not answer is not "gone". Everything else is tried again.
- **D3** A delete is always asked about, whatever "Confirm before deleting" says: the card does not know what its first run was asked. The question is the usual one, planned again.
- **D4** Answers about names already there are not kept. The new run asks them again; an extraction follows Settings, as the first did, and asks for a password again.
- **D5** The new run is a new card, and the failed one goes. Until a question is answered with yes the failed card stays.
- **D6** The retry of a resumed job that failed forgets the job's journal as it is taken: "Continue" on it later would copy its old plan over files changed since.

## 3. User-facing behavior
1. **Try again** is on the floating card and on the operation's row in the Status Center. There is none when nothing is left.
2. By keyboard: the command "Status Center" (Ctrl+Shift+P; Settings can give it a key) opens it, Tab reaches the button, Enter or Space presses it. A screen reader hears "Try again" and the operation's title.

## 4. Functional contracts

### Contract: RETRY_ONLY_LEFT
- **Given** a failed run, its arguments, what the engine reported and what is on the disk, **then** what is kept for a retry is as D2 says, and nothing is kept when nothing is left
- **Check:** test

### Contract: RETRY_ONCE
- **Given** a failed operation with something left, **when** it is retried twice, **then** it runs once, and a journal it was resumed from is gone (D6); a running, finished or cancelled operation offers no retry
- **Check:** test

### Contract: RETRY_ASKS
- **Given** a retry of a delete, **then** nothing is deleted before the question is answered with yes; a transfer or extraction goes through the first run's own path with its questions
- **Check:** review — pending (`status_center.rs` `retry`: the delete starts only in the prompt's button)

### Contract: RETRY_REACHABLE
- **Given** a failed operation, **then** the button is reached and pressed as §3.2 says
- **Check:** run — pending: `cargo run -p rf-app --bin rustyfiles` on a real window with Narrator, light and dark

## 7. Failure modes
| Trigger | Response |
|---|---|
| The retry fails too | a new failed card with what is left then |
| No window to ask a delete in | nothing is deleted, the card stays |

## 10. Test design
| Risk (what breaks, for whom) | Test (file::name) | Covers | Origin | Status |
|---|---|---|---|---|
| Items already done are copied or deleted again, or left ones are forgotten | crates/rf-app/src/status_center.rs::a_retry_takes_only_what_is_left | RETRY_ONLY_LEFT | design | green |
| An unplugged drive reads as "all moved" and the rest is never offered | crates/rf-app/src/status_center.rs::an_item_on_a_drive_that_is_away_is_not_gone | RETRY_ONLY_LEFT | design | green |
| A double click runs a move or delete twice | crates/rf-app/src/status_center.rs::a_failed_operation_is_retried_once | RETRY_ONCE | design | green |
| A file edited after the retry is overwritten by a later "Continue" | crates/rf-app/src/status_center.rs::a_retried_resume_is_not_offered_again | RETRY_ONCE | bug | green |
## 12. Changelog
- 2026-12-22 — created in `draft`.
- 2026-12-22 — D6: a retried resume forgets its journal (review finding).
