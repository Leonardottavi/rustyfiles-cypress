# Desktop interface: what is there

The observed interface of `crates/rf-app` (Windows; the Linux build shares it). It records what the
source shows on 2026-12-21, with the accessibility, Dock and Liquid UI changes of 2026-12-22, not a target. Read
statically: no window was looked at, and no screen reader or contrast theme was tried. Paths are relative to `crates/rf-app/src/`.

- Token names, values and measured contrast: [`tokens.md`](tokens.md).
- Looking at a change in a real window: `skill.review-rendered-ui`.
- Code structure and ownership: `subsystem.app-ui`. Framework rules: `expertise.gpui`.
- Standards: [Windows accessibility guidance](../sources/normalized/desktop-ui-windows.md),
  [WCAG 2.2 for desktop software](../sources/normalized/desktop-ui-wcag.md).
- Evidence: growth ledger `app-ui` §2, §9 to §12, §14, checked against source where it is cited here.

## Direction in the code

- Windows 11 Fluent surfaces with softer corners and fills, and calm secondary text (`theme.rs:1-2`).
- The chrome is a system material (Mica by default). Files sit on one translucent layer above it.
- Selection is a quiet neutral fill plus a short accent bar at the row's edge. The accent is the
  user's own Windows accent colour (`theme.rs:217-220`, `selection_pill`).
- Dialogs are drawn by the app, so that questions look like the rest of it (`prompt.rs:1-4`).
- "Windows File Explorer look" is an optional second appearance, off by default
  (`docs/design/windows-file-explorer-theme.md`).

The rationale for the direction as a whole is not recorded.

## Windows and flows

| Surface | Source | What the user does there |
|---|---|---|
| Main window | `workspace.rs` `Workspace` | Tabs (horizontal or vertical), address row, command bar, sidebar, one or two panes, preview pane, shelf, notice strip |
| Folder view | `folder_view.rs` `FolderView` | Details, Grid (Tiles, Cards, List, Photos) and Miller Columns |
| Open / Save window | `picker.rs` | Stands in for other programs' file dialogs when the user turns that on |
| Dialogs | `prompt.rs`, `conflict_dialog.rs` | One at a time; a card in the window, or a window of its own when the card does not fit |
| Settings | `settings_view.rs`, `settings_nav.rs` | A page in a tab: 12 categories, 47 sub-pages, search across settings |
| Command palette, quick search | `command_palette.rs`, `quick_search.rs` | Run a command, go to a path, find apps and files |
| Status centre | `status_center.rs` | Progress of file operations, with pause and cancel |
| DirectLook | `look/window.rs` | Preview a file in its own window |
| Menus, flyouts, lists | `fluent_menu.rs`, `flyout.rs`, `select_box.rs` | Each opens as a popup window |
| Dock (experimental) | `dock/` | Islands along the bottom, left or right screen edge, in a process of their own; Win+T walks them by keyboard |

Properties, Downloads, Ferry, disk usage, duplicates, bulk rename, archive, Recycle Bin, organizer
and add-ons have views of their own; their layouts were not read.

The main window's minimum size is 320 x 240 on Windows and 720 x 420 elsewhere
(`lib.rs` `MAIN_WINDOW_MIN_SIZE`).

**Name conflict during a copy.** Three answers for everything (replace, skip, keep both), or "Choose
for each file", which lists every item with both versions' size and date. The copy waits for the
answer, and closing the dialog any way also ends that wait (`conflict_dialog.rs:1-4`, `Drop`).

**Settings.** A change applies at once and is saved in the background; there is no Apply button.

## Components

| Component | Home | Notes |
|---|---|---|
| Switch, button, icon button, drop-down, card, expander, section, link row | `settings_view.rs` | Shared by the Settings pages. A setting's control wraps under its words when the row is narrow |
| Slider | `settings_view.rs` `slider_for` | Arrow keys work while it has the focus |
| Glass versions of the controls | `liquid.rs` | Used when `Palette::liquid` is set; one place decides |
| Dialog | `prompt.rs` `Button`, `Kind`, `Choice`, `Check` | Button kinds Primary, Normal, Danger |
| Empty state | `folder_view.rs` `empty_state` | 40 px icon, title, optional second line |
| Selection bar | `theme.rs` `selection_pill` | Joins across neighbouring selected rows |
| Inputs, icons, tooltips | gpui-component, `IconName` | Themed by `settings.rs` `apply_component_theme` |

Views take their colours from `Palette::for_window`. `Palette::light()` and `dark()` lack the
material, theme-folder, glass and Explorer adjustments.

## States

| State | Behaviour |
|---|---|
| Loading a folder | Nothing for 400 ms, then a loader icon and "Loading…"; a search shows its stage instead (`folder_view.rs` `SLOW_LOAD`) |
| Empty | An empty folder and a search with no match have different texts |
| Error | Warning icon, the translated error, then "Couldn't open folder". A drive without a disk or card asks for one |
| Invalid dialog input | The dialog stays open with the message under the field (`prompt.rs` `OnButton`) |
| Recycle Bin | Has its own loading text, and says when the bin could not be read completely |
| Progress | Status centre cards; their finished and failed looks are not recorded |
| Disabled | Present in drop-downs (`dropdown_with_disabled`) and the glass switch; a rule for all controls is not recorded |

Texts above are the English versions; the source strings are Turkish.

**Motion.** "Animations" follows Windows' animation setting unless the user forces it on or off
(`rf-settings` `animations`). Folder transitions are off by default. `settings.rs`
`follow_animations` hands it to the toolkit's reduce-motion flag: at the start of the main program, DirectLook, the Dock and the
update splash, when the setting changes, and when a tab opens. With "follow Windows", a change in Windows
arrives at the next tab or setting change. The splash's animated logo still plays. No test covers this.

## Keyboard

- Tab and Shift+Tab move between the address bar, the folder tree and the file list; the Open / Save
  window adds its name box (`actions.rs:319-328`, `workspace.rs` `cycle_focus`). A setting,
  `tab_focus_cycle`, adds the tab bar.
- F6 switches between the two file panes. Shift+F6 moves the selected items to the other pane
  (`actions.rs:379,408`).
- Win+T puts the keyboard in the Dock: arrows, Tab, Home and End walk the items, Enter opens, the Menu key
  opens the item's menu, Escape leaves. Rules: [SPEC-0004](../specs/SPEC-0004-dock-keyboard.md).
- In a dialog, Tab and the arrows move over the buttons, Escape closes, and Enter presses the first
  Primary button, else the first Danger one. So Enter confirms a permanent delete; this is
  deliberate (issue 42, test in `prompt.rs`). A held Enter does not answer, in the conflict dialog either.
- In the conflict dialog, Enter on a focused button presses that button; elsewhere it gives the highlighted answer.
- On the desktop, dialogs stand outside the view's key context, so their keys do not reach the icons behind.
- Settings buttons and switches are tab stops that Enter and Space activate.

## Right-to-left

Arabic, Hebrew and Persian mirror the layout of every window except the Dock's surfaces
(`i18n.rs` `set`, `keep_left_to_right` in `dock/`). Names get direction isolates for display and in
the rename box, and those marks never reach the file name (`rtl.rs`). `README.md` and a comment in
`crates/rf-i18n/src/lib.rs` still say the layout is not mirrored; the code does it. The mirrored
windows were not looked at.

## Accessibility: where it stands

No conformance target is recorded; the floor is `product`'s to set. The table compares the source
with the two standards linked above.

| Requirement | Stance | Evidence |
|---|---|---|
| Name, role and state on custom controls (4.1.2) | Partial | Roles are set in `workspace.rs`, `folder_view.rs`, `sidebar_tree.rs`, `sidebar_groups_view.rs`, `settings_view.rs`, `liquid.rs`, `fluent_menu.rs`, `prompt.rs`, `conflict_dialog.rs`, `select_box.rs`, `quick_commands.rs` and `dock/keys.rs`, among others. Settings switches and buttons have a role, and a name where the caller gives one. Not tried with a screen reader |
| Open / Save window for screen readers | Partial | A separate UI Automation provider exposes the window, name box, accept and cancel (`crates/rf-win/src/picker_uia.rs`) |
| Status messages announced (4.1.3) | None found | No live-region call in `rf-app` |
| Visible focus (2.4.7) | Partial | One 2 px ring (`Palette::focus_ring`) on drop-downs, Settings switches and buttons, the conflict dialog, add-ons, organizer, duplicates and the command bar's custom commands; a source test holds the touched files to it. The Dock has its own ring, and `quick_commands.rs` keeps a 1 px one. Not seen on a window; other controls were not checked |
| Keyboard access (2.1.1) | Partial | See Keyboard; not audited per surface |
| F6 cycles the major panes (Windows) | Departs | Tab does this; F6 is taken by the file panes |
| Text contrast 4.5:1 (1.4.3) | Met by the text tokens on opaque grounds | [`tokens.md`](tokens.md); a test holds `text_tertiary` to it. Over glass, `veil.rs` thickens the veil until `text` and `text_secondary` reach 4.5:1 for the mean brightness behind: calculated and tested, not measured on a window. A bright patch, a hovered or marked sidebar row and an inactive tab are outside that sum. Over Mica and Acrylic: not measured |
| Contrast themes (Windows) | Partial | The app windows and popups follow them, the Dock and switcher do not: `subsystem.app-ui` |
| Text size | Partial | In-app 75 to 125 percent, times Windows' Text size (100 to 225). List rows grow with it; fixed px text, the Cards layout and some panels do not: `subsystem.app-ui` |
| Reduced motion | Follows Windows, in every process that opens windows | See Motion for the limits |
| Alternative to dragging (2.5.7) | Partial | Keys exist for moving items to the other pane; other drags were not checked |
| Target size 24 x 24 (2.5.8) | Not audited | The glass switch has a 24 px high target (tested). The classic Settings switch is 40 x 20; whether spacing makes up for it was not checked |

Controls from gpui-component may bring roles of their own; that was not checked in the fork.
Screen-reader behaviour needs a manual pass, for example with Narrator.

## Not recorded

- Layout details of the views listed above without a description, and of the preview pane and dock.
- The behaviour of the GPUI fork.
- The macOS interface: it is a separate AppKit app (`subsystem.cross-platform`). Its palette is
  copied from `theme.rs`, and whether the two must look alike is not recorded.
