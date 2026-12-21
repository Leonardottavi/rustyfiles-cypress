---
id: subsystem.app-ui
tier: 2
kind: subsystem
title: app-ui — the GPUI interface of rf-app (windows, views, settings pages, dock, themes, texts)
repo: crates/rf-app/src/workspace.rs
owns:
  - app-ui.menu
  - app-ui.window-map
  - app-ui.settings-ui-rules
  - app-ui.text-rules
  - app-ui.theme-rules
requires:
  - expertise.gpui
peers:
  - subsystem.app-features
  - subsystem.windows-integration
  - subsystem.core-data
artifacts:
  - design/desktop-ui.md
  - design/tokens.md
load_when:
  - "change a window, a view, a menu or a dialog"
  - "settings page, add a setting, settings row"
  - "theme, palette, Mica, Acrylic, glass, dark, black"
  - "translate a text, interface language, i18n, right to left, RTL"
  - "file list, folder view, tabs, sidebar tree, address bar, preview pane"
  - "dock island, start panel, desktop view, Alt+Tab switcher"
  - "keyboard shortcut, keymap, focus, screen reader, accessibility"
est_tokens: 1200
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

**Texts.** User-visible text is Turkish inside `t!("...")`; the English pair goes in `i18n_en.rs`.
The Turkish literal is the translation key, so editing it orphans every locale. `locales/*.json` is
the maintainer's; do not edit it. Set the language through rf-app's `i18n::set`, not
`rf_i18n::set`: only the first also reaches rf-win and rf-archive errors (`i18n.rs:8-11`).

**Settings.** A new `Settings` field must be placed on a page or in a keep list
(`settings_reset.rs`, test `every_field_is_on_a_page_or_kept_or_named`), is off by default unless it
fixes something, and has its own switch. A change applies at once and is saved off the UI thread
(`settings.rs:265`). Private fields are kept out of reset and export (`KEEP_PRIVATE`,
`PRIVATE_KEYS`).

**Colours.** Views take colours from `Palette::for_window` (`theme.rs:271`). `Palette::light()` and
`dark()` lack material, theme-folder, glass and Explorer overrides.

**Threads.** Render and event code never touches disk, shell or network; use the background executor.

## Sharp edges

All 2026-12-21, from static reading, not reproduced.

- Two dock texts have no English pair and show in Turkish: `dock/hyperisland/view.rs:129-130`.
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
  real window in a copy with its own settings (`AGENTS.md`, "Building and trying").

## Where the code is

- `crates/rf-app/src/theme.rs`, `themes.rs`, `theme_bundle.rs`, `icon_theme.rs`: colours, themes, icons
- `crates/rf-app/src/actions.rs`, `keymap_editor.rs`: actions and shortcuts
- `crates/rf-app/src/rtl.rs`, `i18n.rs`, `i18n_en.rs`, `locales/`; engine in `crates/rf-i18n`
- `themes/`, `themes.json`: shipped and community themes

## Leaves

- `design/desktop-ui.md`: load when the layout, interaction states or accessibility of a surface is
  the task.
- `design/tokens.md`: load when a colour, size, material or font value changes.

## Neighbours

- `subsystem.app-features`: what an action does; cross when the change goes past drawing.
- `subsystem.windows-integration`: materials, native menus, thumbnails, drag and drop.
- `subsystem.core-data`: the `Settings` struct, merge-save and the i18n engine.
