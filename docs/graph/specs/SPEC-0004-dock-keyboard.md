---
status: draft
status_date: 2026-12-22
owner: implementer
---

# SPEC-0004: the Dock from the keyboard
## 0. Metadata
- **Identifier:** SPEC-0004-dock-keyboard · **Date:** 2026-12-22
- **Contract form:** kinds · **Trust path:** no · **Sign-offs:** product [ ] · architect [ ] · tester [ ] · security [ ]

## 1. Summary
The Dock's islands are never activated, so nothing in them can be reached without a pointer. Win+T, Windows' own chord for the taskbar, puts the keyboard in the Dock; the arrows walk its items, Enter opens, the Menu key opens the item's menu, Escape goes back.

## 2. Scope and decisions
- **In:** every item of the three islands on the monitor with the pointer (Start, search, launchers, apps, places, tray icons and chevron, status buttons, clock, bell, show desktop), at all three edges.
- **Out:** moving icons by key, window previews by key, Win+B, a setting of its own.
- **D1** Win+T is taken exactly when Win+1..9 are (`Shared::digits_on`: the Windows-key switch is on and the Dock runs). Otherwise it is Windows'. No new setting.
- **D2** One walk owns the keys. The tray strip's own walk, which no key reached, becomes part of it.
- **D3** Enter and Menu first give the keyboard back to the previous window, once the key is released, then do what a mouse click does. So each panel and menu remembers the user's program, and the input-language actions reach it. After a menu closes the keyboard is in that program, not in the Dock.

## 3. User-facing behavior
1. Win+T: a ring in the accent colour on the first app (the first item when there is none). Win+T again: the next item.
2. Bottom: Left and Right; left or right edge: Up and Down. Tab and Shift+Tab, Home and End work at every edge. The ends join.
3. Enter or Space opens; an app already in front is not minimised. Menu or Shift+F10 opens the item's menu, at the item.
4. Escape gives the keyboard back. An auto-hidden Dock comes up and stays while the keyboard is in it.

## 4. Functional contracts

### Contract: DOCK_KEY_CHORD
- **Given** the key layer, **when** Win+T is pressed, **then** it is swallowed with its release and posted once if `digits_on`, and passes untouched otherwise; log-only mode focuses nothing
- **Check:** test

### Contract: DOCK_KEY_WALK
- **Given** the items in drawn order and an edge, **when** a key is pressed, **then** the ring moves as §3.2 says; it stays on its item when others come or go, and goes to the nearest one when its item is gone
- **Check:** test

### Contract: DOCK_KEY_ACTIONS
- **Given** the ring on an item, **when** Enter or Menu is pressed, **then** the item's click or menu runs after the previous window has the keyboard back
- **Check:** run — pending: `cargo run -p rf-app --bin rustyfiles` on a real screen, each kind of item at the bottom and at one side

### Contract: DOCK_KEY_NO_STEAL
- **Given** no Win+T, a full-screen program, or an open Dock panel or menu, **then** no island takes the foreground; when another window takes it during the walk, the walk ends and leaves it there
- **Check:** review — pending (`dock/keys.rs` holds the only caller of `take_keyboard`)

### Contract: DOCK_KEY_SEEN
- **Given** the ring on an item, **then** it is drawn inside the item's box, and the item is reported as a focused button with its name
- **Check:** review — pending (screenshots in light and dark, Narrator)

## 7. Failure modes
| Trigger | Response |
|---|---|
| Windows refuses the foreground | the walk ends after the panels' grace time; nothing else changes |
| The previous window is gone; the Dock's monitor is gone | nothing is given back and the action still runs; the walk ends |

## 9. Acceptance criteria
- [ ] AC-1: every item can be reached, opened and left without a pointer — maps to DOCK_KEY_CHORD, DOCK_KEY_WALK, DOCK_KEY_ACTIONS
- [ ] AC-2: typing never goes to the Dock unasked — maps to DOCK_KEY_NO_STEAL

## 10. Test design
| Risk (what breaks, for whom) | Test (file::name) | Covers | Origin | Status |
|---|---|---|---|---|
| Win+T dead for users without the Dock | crates/rf-win/src/winkey/layer.rs::win_t_is_taken_only_while_the_digits_are | DOCK_KEY_CHORD | design | green |
| Log-only mode takes the keyboard | crates/rf-app/src/shell/keylayer.rs::win_t_puts_the_keyboard_in_the_dock_and_says_so | DOCK_KEY_CHORD | design | green |
| Arrows dead or reversed on a side Dock | crates/rf-app/src/dock/keys.rs::the_arrows_follow_the_docks_axis | DOCK_KEY_WALK | design | green |
| Enter opens another item than the marked one | crates/rf-app/src/dock/keys.rs::the_ring_stays_on_its_item | DOCK_KEY_WALK | design | green |

## 12. Changelog
- 2026-12-22 — created in `draft`.
