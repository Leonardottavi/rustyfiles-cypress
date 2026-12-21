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
load_when:
  - "change a window, a view, a menu or a dialog"
  - "settings page layout, settings row"
  - "theme file, theme colours, custom theme, built-in theme"
  - "theme, palette, Mica, Acrylic, glass, dark, black"
  - "mirrored layout, right to left"
  - "file list, folder view, tabs, sidebar tree, address bar, preview pane"
  - "dock island, dock icon, dock panel, start panel, desktop view, Alt+Tab switcher"
  - "keyboard shortcut, keymap, focus, screen reader, accessibility"
est_tokens: 1050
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

**Colours.** Views take colours from `Palette::for_window` (`theme.rs:271`). `Palette::light()` and
`dark()` lack material, theme-folder, glass and Explorer overrides.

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
- No Windows High Contrast handling was found (search of `crates/`).
- Interface tests check pure functions; no `gpui::test` was found. A visible change needs a look at a
  real window in a copy with its own settings: `skill.review-rendered-ui` has the steps.

## Where the code is

- `crates/rf-app/src/theme.rs`, `themes.rs`, `theme_bundle.rs`, `icon_theme.rs`: colours, themes, icons
- `crates/rf-app/src/actions.rs`, `keymap_editor.rs`: actions and shortcuts
- `themes/`, `themes.json`: shipped and community themes

## Leaves

- `design/desktop-ui.md`: load when the layout, interaction states or accessibility of a surface is
  the task.
- `design/tokens.md`: load when a colour, size, material or font value changes.

## Neighbours

- `skill.review-rendered-ui`: load before reporting a visible change as done.
- `subsystem.app-features`: what an action does; cross when the change goes past drawing.
- `subsystem.windows-integration`: materials, native menus, thumbnails, drag and drop.
- `subsystem.settings`: a setting's value, page and saving.
- `subsystem.interface-texts`: any text the user reads.
