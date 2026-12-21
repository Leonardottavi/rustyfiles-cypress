# GPUI: the standard and this project's stance

Read statically on 2026-12-21. The standard is upstream 0.3.0's guidance; the project runs a fork that was
not read. Counts are text searches over `crates/rf-app/src`. Pins:
[libraries/gpui.md](../libraries/gpui.md).

## The standard

From the [GPUI guides](../sources/normalized/gpui-framework.md) and
[GPUI Kit](../sources/normalized/gpui-kit-1.0.md).

1. No blocking I/O, heavy work or `thread::sleep` on the foreground thread. Wait with the background
   executor's timer.
2. `update` does not redraw; call `cx.notify()`. Never touch an entity through its handle inside its own
   update.
3. Keep, await or detach every `Task`. Dropping one cancels it at its next `.await`.
4. Use `WeakEntity` for back references.
5. Long lists of equal rows use `uniform_list`.
6. An id alone exposes nothing to a screen reader: set a role and a name. Ids stay stable across frames
   and never come from row positions in a list that reorders.
7. GPUI does not bind Tab; the app binds it and sets the order.
8. Test views with `#[gpui::test]`; assert through the accessibility tree.
9. Upgrade all gpui crates together.

## Where this project stands

| Point | Stance | Evidence |
|---|---|---|
| 1 foreground thread | a project rule (`AGENTS.md`), widely followed: 165 lines with `background_spawn`; 75 lines with `thread::sleep`, whose threads were not checked | `ui_stall.rs` and `rf_win::ui_watch` log a blocked window |
| 4 back references | `WeakEntity` in 22 files | `archive_dialog.rs:36` |
| 5 lists | `uniform_list` in 12 files | `bulk_rename.rs:494` |
| 6 roles and names | partial: only four files set a role | `folder_view.rs`, `sidebar_groups_view.rs`, `sidebar_tree.rs`, `workspace.rs` |
| 9 upgrades | met and tested | `lib.rs`, `the_lock_file_has_one_window_layer_and_it_is_our_fork` |

## Departures

- **No `#[gpui::test]`.** Interface logic is tested as pure functions, and a visible change is checked on
  a real window (`AGENTS.md`). No reason is recorded for leaving GPUI's test support out.
- **Contrast themes.** No handling of Windows contrast themes was found in the app, and upstream has none.
  The interface stance is in [design/desktop-ui.md](../design/desktop-ui.md).

## What was not measured

Points 2, 3 and 7 call by call; whether ids are stable; every foreground path for blocking calls; roles
that kit components set by themselves; the fork's differences.
