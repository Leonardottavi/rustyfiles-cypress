---
status: draft
status_date: 2026-12-22
owner: implementer
---

# SPEC-0003: recovery after a crashing menu extension and after a shell fall-back

## 0. Metadata
- **Identifier:** SPEC-0003-recovery-after-a-crash · **Date:** 2026-12-22
- **Contract form:** kinds
- **Trust path:** no
- **Sign-offs:** product [ ] · architect [ ] · tester [ ] · security [ ]

## 1. Summary
Other programs' menu handlers run inside rustyfiles, so one faulty handler can end it at every right-click. After such an end the menu opens without them, says so, and offers them back. And when the shell guard gave Explorer back, the app says why; switching shell mode on again forgets it.

## 2. Scope and decisions
- **In:** the shell's menu query (`ctxmenu.rs` `build`, `build_deferring`, `fill_deferred`, `show`, and a submenu a handler fills while the classic menu is open) and the packaged commands' (`pkgverbs.rs` `for_items`), in every process of the app; `fallback_reason` in `shell-state.json`.
- **Out:** a crash while a command runs (`invoke`, `invoke_verb`, a command chosen in the classic menu), while a handler draws a row or answers a key in an open classic menu, or later on a handler's own thread; naming the faulty extension; "Open with" handlers.
- **D1** One mark file per process in `<settings folder>\shell-menu\`, open with no sharing while the process lives. It holds one byte while a query runs and is empty otherwise. A file that can be opened belongs to a process that ended; with a byte in it, that process ended inside a query. Process ids and times are not compared, so other windows and processes never look dead.
- **D2** The file `off` in that folder is the switch: written when such an end is found, removed by the user's button, read before each query. All processes of the app follow it without a message.
- **D3** The file work is on the thread that asks the shell, or a background one. The writes are not flushed: a killed process keeps them, a power cut may lose them, which only misses a report.
- **D4** A query running for over 3 s is a hang, not a crash (`sta.rs` leaves its thread behind): the next query stops counting it, and a normal quit empties the mark.
- **D5** "Seen" of a fall-back is the key `fallback_told` in `shell-state.json`; the reason itself stays, because the guard needs it to finish a fall-back that was cut off. All of this is reversible: an older version ignores the files and the key.

## 3. User-facing behavior
1. The strip at the window's foot: "rustyfiles closed unexpectedly while other programs were adding their commands to the right-click menu. Those commands are left out for now." with **Bring them back** and **OK** (hides it until the next start).
2. Meanwhile our own menu opens with all its own rows, also where Windows' classic menu is set.
3. After a fall-back the strip says once why Explorer is the shell, with **OK**.

## 4. Functional contracts

### Contract: MENU_CRASH_TURNS_EXTENSIONS_OFF
- **Given** a process that ended inside a menu query, **when** a process of the app next starts or asks for a menu, **then** no handler is asked, in this run and later ones, until the user brings them back
- **Check:** test

### Contract: MENU_GUARD_NO_FALSE_ALARM
- **Given** a query running in another live process or thread, a process that ended outside a query, or a query that hung before a normal quit, **when** the marks are read, **then** the extensions stay on
- **Check:** test

### Contract: MENU_GUARD_IS_CHEAP
- **Given** a normal right-click, **when** the mark is set and cleared, **then** it costs under 1 ms and nothing on the interface thread
- **Check:** run — `cargo test -p rf-win --lib a_mark_costs -- --ignored --nocapture` (2026-12-22, unoptimized: 42 µs)

### Contract: FALLBACK_REASON_TOLD_ONCE
- **Given** a recorded fall-back and Explorer as the shell, **when** the app starts, **then** the reason shows until answered, and a new fall-back shows again; a one-time reason (Safe Mode, Shift) shows only while the switch is on
- **Check:** test

### Contract: SHELL_ON_FORGETS_FALLBACK
- **Given** a recorded fall-back, **when** shell mode is switched on, **then** the reason, its flags and the crash list go and every other key stays; without a state file none is made
- **Check:** test

## 7. Failure modes
| Trigger | Response |
|---|---|
| The mark cannot be written | the menu works as before, unguarded; one log line |
| `shell-state.json` is of a newer version or cannot be saved | logged; nothing is changed |

## 10. Test design
| Risk (what breaks, for whom) | Test (file::name) | Covers | Origin | Status |
|---|---|---|---|---|
| The app dies at every right-click; no ordinary run reaches it | crates/rf-win/src/menu_guard.rs::an_end_inside_a_query_turns_the_extensions_off_until_brought_back | MENU_CRASH_TURNS_EXTENSIONS_OFF | design | green |
| Everybody with two windows loses their extensions | crates/rf-win/src/menu_guard.rs::live_idle_and_hung_processes_raise_no_alarm | MENU_GUARD_NO_FALSE_ALARM | design | green |
| Signing out while a menu handler runs turns the extensions off; the end of a session skips what follows the event loop | crates/rf-app/src/lib.rs::menu_guard_tests::a_sign_out_during_a_menu_is_no_crash | MENU_GUARD_NO_FALSE_ALARM | security control | green |
| The reason nags, or never shows | crates/rf-shellguard/src/statefile.rs::a_fall_back_is_told_once | FALLBACK_REASON_TOLD_ONCE | design | green |
| The guard ends shell mode again after it was switched on, by an old record | crates/rf-win/src/shell_switch.rs::switching_on_forgets_the_last_fall_back | SHELL_ON_FORGETS_FALLBACK | design | green |

## 12. Changelog
- 2026-12-22 — created in `draft`.
- 2026-12-22 — security finding (fix-final): one row in §10 for a sign-out during a menu.
- 2026-12-22 — §2 corrected to the code: a submenu filled in an open classic menu is inside the guard (`ctxmenu.rs` `show`); no contract changed.
