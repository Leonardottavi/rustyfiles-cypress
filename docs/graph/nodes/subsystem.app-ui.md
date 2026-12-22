---
id: subsystem.app-ui
tier: 2
kind: subsystem
title: app-ui — the GPUI interface of rf-app (windows, views, dock, themes)
repo: crates/rf-app/src/workspace.rs
owns:
  - app-ui.menu
  - app-ui.window-map
  - app-ui.theme-rules
  - app-ui.windows-accessibility-settings
  - app-ui.dock-edges-and-keyboard
requires:
  - expertise.gpui
peers:
  - subsystem.app-features
  - subsystem.windows-integration
  - subsystem.settings
  - subsystem.interface-texts
  - skill.review-rendered-ui
artifacts:
  - design/desktop-ui.md
  - design/tokens.md
  - design/liquid-ui-2.md
  - specs/SPEC-0002-dock-left-edge.md
  - specs/SPEC-0004-dock-keyboard.md
load_when:
  - "change a window, a view, a menu or a dialog"
  - "settings page layout, settings row"
  - "theme file, theme colours, custom theme, built-in theme"
  - "theme, palette, Mica, Acrylic, glass, dark, black"
  - "mirrored layout, right to left"
  - "file list, folder view, tabs, sidebar tree, address bar, preview pane"
  - "dock island, dock icon, dock panel, start panel, desktop view, Alt+Tab switcher"
  - "Windows contrast theme, high contrast, Windows text size, text scaling"
  - "dock position, dock on the left, dock edge, Win+T, keyboard in the dock"
  - "reduced motion, focus ring, scrim, dialog keys, held Enter"
  - "keyboard shortcut, keymap, focus, screen reader, accessibility"
est_tokens: 1800
---

# app-ui

## What this is

The interface half of `crates/rf-app`: what is drawn and how it reacts. What an action does to
files, the network or the disk is `subsystem.app-features`; both live in the same crate, so a file
in `crates/rf-app/src` may belong to either.

## What you must know

**Windows and views.** Every window runs in `rustyfiles.exe`; `main` picks the role from `argv[1]`.

| Surface | Code (`crates/rf-app/src/`) | Process |
|---|---|---|
| Main window: tabs, sidebar, address bar, shelf | `workspace.rs` (`Workspace`, its `Render`) | main |
| File list: Details, Grid, Columns | `folder_view.rs`, `folder_view/` | main |
| Settings | `settings_view.rs`, `settings_nav.rs`, `settings_rows.rs` | main |
| In-app dialogs, copy conflicts, menus | `prompt.rs`, `conflict_dialog.rs`, `fluent_menu.rs` | main |
| Dock islands and panels | `dock/` (`--dock`, started by `dock/control.rs` `sync_process`) | own |
| Desktop, switcher, key layer | `shell/` (`--shell`, the same process as the dock) | own |
| DirectLook | `look/` (`--directlook`) | own |
| Open/Save picker | `picker.rs` (`--pick`) | one per request |

**Texts and settings.** A new or changed text follows `subsystem.interface-texts`; a new setting and its
place on a page follow `subsystem.settings`.

**Colours.** Views take colours from `Palette::for_window` (`theme.rs`). `Palette::light()` and
`dark()` lack material, theme-folder, glass and Explorer overrides.

**Shared looks.** Take the scrims, `ON_MEDIA`, `DISABLED`, `RADIUS_XS`, `micro()`, `Palette::focus_ring`, `float_card`,
`success` and `warning` from `theme.rs`, never a literal (`design/tokens.md`). Text over glass gets its veil from `veil.rs`.
Animations: `settings::follow_animations` hands the setting to the toolkit; every process that opens windows calls it at start.

**Dialogs.** Draw a dialog beside the view, not inside its key context: inside the desktop's, Enter, Delete and the arrows
acted on the icons behind (`shell/desktop/view.rs`). A held Enter (`ev.is_held`) must answer nothing, and is stopped there.

**Windows' accessibility settings.** `theme::follow_system_accent` reads the contrast theme and "Text size"
at start and on registry notices, off the interface thread; a process that opens windows has to call it.
- *Contrast theme:* it has the last word in `Palette::for_window`: Windows' five colours, opaque, no glass or
  material. A popup asks `menu_material` or `popup_material`. Not covered: the Dock and the window switcher.
- *Text size:* `settings::text_rem` and `text_scale` multiply the app's 75 to 125 percent by Windows' 100 to
  225. Text set in fixed px ignores it (`text_size(px(..))`, tab titles in `workspace.rs`).
  New text uses rem, or px times `text_scale()`.
- *Row heights:* `theme::text_row(base)` and `row_h()` grow a row with its text and never shrink it; a new list
  row uses them. Hit tests and scroll sums must use the same value. Still fixed: the Cards layout
  (`CARD_ROW_H`) and some panels. Not seen on a window.

**Dock edges and keyboard.** `dock_position` is Bottom, Left or Right. Left mirrors Right to the pixel. Ask
`DockEdge::is_vertical()` for "side dock"; use `edge_axes` to go into the Dock's own axes, `from_edge_axes` to
come out and `edge_point` for a point, never a hand-written swap (SPEC-0002 lists every branch). Win+T puts
the keyboard in the Dock (`dock/keys.rs`, SPEC-0004), only while Win+1..9 are taken too; otherwise the chord
is Windows'. Only `keys.rs` may give an island the foreground.

**Folder changes.** A change notice goes through `soft_reload_for_change` (`folder_view.rs`): during a first load
or a refresh it is remembered, and the folder is read once more after a pause of twice the listing's time.

**Threads.** Render and event code never touches disk, shell or network; use the background executor.

## Sharp edges

All 2026-12-21, from static reading, not reproduced.

- The component root background must stay transparent or Mica disappears (`settings.rs:206`).
- A shortcut binds before a text input sees the key; the `!Input` predicate protects typing
  (`actions.rs:222-233`).
- A side process (`--pick`, `--background`) must never start or stop the dock (`dock/control.rs:341`).
- A debug build needs the 8 MB stack link argument or the first frame overflows
  (`crates/rf-app/build.rs` `debug_stack`).
- An edited `themes/**/theme.toml` needs its new SHA-256 in `themes.json`
  (test at `themes_market.rs:163`).
- Interface tests check pure functions; no `gpui::test` was found. A visible change needs a look at a
  real window in a copy with its own settings: `skill.review-rendered-ui` has the steps.

## Where the code is

- `crates/rf-app/src/theme.rs`, `themes.rs`, `theme_bundle.rs`, `icon_theme.rs`: colours, themes, icons
- `crates/rf-app/src/actions.rs`, `keymap_editor.rs`: actions and shortcuts
- `themes/`, `themes.json`: shipped and community themes

## Leaves

- `design/desktop-ui.md`: load when the layout, interaction states or accessibility of a surface is
  the task.
- `specs/SPEC-0002-dock-left-edge.md`: load when Dock placement, its band or anything that asks the edge changes.
- `specs/SPEC-0004-dock-keyboard.md`: load when a key in the Dock or the Win+T walk changes.
- `design/tokens.md`: load when a colour, size, material or font value changes.
- `design/liquid-ui-2.md`: load when the Liquid look, glass legibility or a new token is the task (draft target).

## Neighbours

- `skill.review-rendered-ui`: load before reporting a visible change as done.
- `subsystem.app-features`: what an action does; cross when the change goes past drawing.
- `subsystem.windows-integration`: materials, native menus, thumbnails, drag and drop.
- `subsystem.settings`: a setting's value, page and saving.
- `subsystem.interface-texts`: any text the user reads.
