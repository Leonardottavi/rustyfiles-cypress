# Session record: the owner's Explorer-replacement directive (2026-12-21 to 22)

## Task
The owner pasted a master engineering directive (full audit, feature repair, Windows 10/11 shell
integration, classic context menu with custom actions, "Liquid" UI, left/right/bottom Dock,
performance, recovery, verification) and set it as the session goal: "execute the prompt pasted".

## Done, uncommitted on top of 2f98b869
- Defects: mixed network/local delete; picture rotation loss; soft-reload errors; filter carried into
  history; desktop-drop command injection and the quoting and launcher findings that followed.
- Added: custom commands in the context menu (SPEC-0001), Left Dock (SPEC-0002), menu crash guard and
  fall-back reason (SPEC-0003), Dock keyboard with Win+T (SPEC-0004), contrast theme, Windows text
  size, accessible names.
- Later the same day: "Try again" on failed operations (SPEC-0005); changes noticed during a folder's first
  load are kept; list rows grow with the text size; a delete to the bin no longer loses a path over 260 characters; delete,
  copy, move and FTP upload act on the chosen item when its name ends in a dot or a space. What is still open:
  `crosscut.data-integrity`, "Sharp edges".
- Final test run 6982 passed, 4 failed (as in the baseline), 87 ignored; the release build passes. First before
  and after measurement: no difference (verification runbook, "Performance").

- Third close-out, corrects the two items above: FTP cuts delete only what is proven to have come down, upload
  collisions keep both items, flatten and both elevated deletes act on the chosen item. The final test run is w8
  (`target/audit/w8-test.log`), filled by the session; 6982 was the run before these fixes.

## Not done
See `../grill.md` §12 rows 46 to 71. Against the directive, notably: the classic Windows menu is not the
default, no visual "Liquid UI 2.0" redesign was made, no window check of the new interface, no Windows 11 run, specs still draft, SPEC-0001's security
signature open, no independent review of the FTP, flatten and elevated delete fixes.

## How to resume
- Local rustc 1.99 cannot build the pinned GPUI. For one command: `RUSTC_BOOTSTRAP=1` and
  `RUSTFLAGS="-C target-feature=+crt-static -Zcrate-attr=feature(drop_guard,trim_prefix_suffix)"`.
  A newer stable toolchain removes the need.
- Test logs and worker briefs are in the ignored `target/audit/`.
- Scratch with several GB of probe builds is in `target/tmp/` and `target/w2-view-iso/`; deleting it
  waits for the owner.
- Commits, if asked: one change each (`AGENTS.md`), and none of the CYPRESS files in an upstream branch.

## Canonize status

Second close-out, 2026-12-22 (close-2):

- Done: long paths, dot and space names → `crosscut.data-integrity`, `data-integrity.names-and-lengths`
- Done: retry → `subsystem.app-features`, `app-features.retry`; SPEC-0005
- Done: first-load changes, row heights → `subsystem.app-ui`
- Done: manifest copy → `libraries/gpui.md`, gotchas
- Done: test, build and performance numbers → `runbooks/verification.md`
- Not done → `grill.md` §12, rows 60 to 66
- retirable harness entries: none
- code-anchor: .cypress/ is unusable (no descriptor-relative file calls on this platform); nothing written

Third close-out, 2026-12-22 (close-3):

- Done: FTP, upload, flatten and elevated delete rules → `crosscut.data-integrity`, `data-integrity.operation-invariants`
- Done: open server and device gaps → `crosscut.data-integrity`, `data-integrity.known-gaps`; `grill.md` §12, rows 67 to 71
- Done: helper version 9 and moved line references → `api/local-ipc.md`
- Done: journal tests take turns, Linux check → `runbooks/verification.md`
- Open: final run numbers (w8), filled by the session; SPEC-0001's security signature
- retirable harness entries: none
- code-anchor: .cypress/ is unusable (no descriptor-relative file calls on this platform); nothing written

Fourth close-out, 2026-12-22 (close-4). It corrects "Done" and "Not done" above: the classic menu is now the default,
the nine Liquid UI 2.0 increments are built, and the FTP, flatten and elevated delete fixes were reviewed.

- Done: upload checks, names a server would change → `crosscut.data-integrity`, `data-integrity.operation-invariants`
- Done: start-folder and network-folder rules → `crosscut.trust-boundaries`, `trust-boundaries.program-launch`; SPEC-0001 D7, §7
- Done: classic menu default and its rules → `subsystem.windows-integration`, `windows-integration.classic-menu`
- Done: dialog keys, shared looks, animations → `subsystem.app-ui`, `app-ui.theme-rules`; `design/desktop-ui.md`
- Done: Liquid UI 2.0 tokens → `design/tokens.md`; state and limits per increment → `design/liquid-ui-2.md`
- Not done → `grill.md` §12, rows 72 to 76
- Open: final run numbers (w12), filled by the session; SPEC-0001's security signature
- retirable harness entries: none
- code-anchor: .cypress/ is unusable (no descriptor-relative file calls on this platform); nothing written
