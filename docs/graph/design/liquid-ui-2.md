# Liquid UI 2.0

Status: draft, 2026-12-22. The nine increments are in the working tree, not committed; what is open in each is in "Status of the
increments". The "Now" columns, the gaps and their line numbers below describe the source before them. A target, not a record of what
is there; that is [`desktop-ui.md`](desktop-ui.md) and
[`tokens.md`](tokens.md). Written from source and calculation. **No window was looked at**: "Look" marks what only a
rendered window can settle. Paths are relative to `crates/rf-app/src/` unless they start with `crates/`.

The owner's directive asks for a "Liquid" UI (`plans/sessions/2026-12-22-explorer-directive.md`). Its full wording is not in the
repository and no spec covers it, so nothing here traces to a spec's §3 or §9 yet. The checks in "Increments" are proposals for one.

## Direction

- **Impression:** calm, with one live material. Files stay still and readable; glass is for the chrome and what floats.
- **Three planes.** *Ground*: the window's material (sidebar, tabs, bars). *Content*: one quiet veil over it, where files are.
  *Float*: menus, lists, dialogs. A plane never sits inside another of its kind.
- **Glass carries no text by itself.** A veil lies between the live picture and a letter, as strong as the picture needs.
- **One lens says "you are here".** The sharp lens marks the current place (sidebar entry, tab, Settings entry) and slides
  between places. Hover, buttons and file rows never get one. File selection keeps the neutral fill and accent bar.
- **Capsules are for controls, 8 px corners for surfaces.** Shape tells what can be pressed.
- **Inherited:** the Windows accent, Segoe UI Variable, today's row density, and the classic controls on other materials.

Liquid stays what `liquid.rs:5-7` says: the look of windows that show glass and of the popups opened from them
(`glass.rs` `liquid_decision`). The tokens below serve both looks; only surfaces and control shapes differ.

## Where the parts live

| Part | Home | State |
|---|---|---|
| Colours, radius, row heights, washes, scrims, focus ring | `theme.rs` `Palette`, `RADIUS`, `glass_washes`, `SCRIM_*` | Good base; no elevation or motion scale |
| How dense a veil a text needs over the glass | `veil.rs` | Pure and tested |
| Liquid controls and menu measures | `liquid.rs` | Pure and tested; switch, slider, highlight, menu metrics |
| Popup fill, glass life cycle | `glass_watch.rs` `panel_fill`, `PopupGlass`, `WindowGlass` | One place |
| Lens on a row or tab | `glass.rs` `report_lens`, 4 slots used of 8 (`crates/rf-glass/src/lib.rs:298`) | Good |
| Optics: frost, tint, rim, saturation | `crates/rf-glass/src/gpu.rs` `Look::regular` | Keep; user-set by four sliders |
| Theme folders | `themes/*/theme.toml`, keys in `themes.rs:27` | 15 own themes and the imported `themes/zed` collection; must stay loadable |
| Dock | `dock/look.rs` | A second palette on purpose: it follows the system theme and turns with the picture behind (`dock/tone.rs`) |

## Tokens

New names go in `theme.rs`; values used only over glass go in `liquid.rs`. "Now" is what the source has.

### Type (rem, so that Settings' and Windows' text size both apply)

| Role | Size, weight | Now |
|---|---|---|
| `micro` | 11 px x `text_scale()`, medium | Count badges only. Fixed 9, 10 and 11 px today: `status_center.rs:2548`, `settings_view.rs:86`, `folder_view/sort_ext.rs:383`, `addons_page.rs:1197`, `workspace.rs:8713` |
| `caption` | 12, regular | `text_xs`, 292 uses |
| `body` | 14, regular; semibold for emphasis | `text_sm`, 302 uses |
| `subtitle`, `title` | 18 and 20, semibold | `text_lg` in dialog titles; `text_xl` |

Nothing under 11 px. Fixed `text_size(px(..))` stays only for `explorer_metrics` and in the Dock, which has its own scale.

### Spacing and radius

- Spacing: 2, 4, 6, 8, 12, 16, 24, 32. The toolkit helpers already give these (`gap_2` 232 uses, `gap_3` 124).
  Off the scale: 10 px (38 uses), 14, 7 and 5. They move only when their view is changed for another reason.

| Radius | Value | Used for | Now |
|---|---|---|---|
| `RADIUS_XS` (new) | 4 | Inside a control: tick box, segment, classic menu row | 49 literal `px(4.)` |
| `RADIUS_SM` | 6 | Buttons, fields, rows | Exists; 17 literal copies |
| `RADIUS` | 8 | Cards, dialogs, popups | Exists; 33 literal copies. Bulk rename uses 12 (`bulk_rename.rs:603`) |
| lens | min(height / 2, 14) | The current-place pill | `glass.rs` `LENS_MAX_RADIUS` |
| capsule | height / 2 | Liquid controls and menu highlight | Exists |

A shape inside another takes the outer radius less the gap, never more.

### Elevation

| Token | Value | Used for |
|---|---|---|
| `thumb`, `thumb_held` | y 1 blur 2 at 0.18; y 3 blur 10 at 0.28 | Switch and slider thumbs (`liquid.rs:208,214`; repeated at 352-359) |
| `raised` | `shadow_md` | Drag pictures, small cards |
| `float` | `shadow_lg` with a 1 px `border` | In-window dialogs, palettes, toasts |

A popup with a window of its own takes the system's shadow. The Dock's shadow is the engine's (`Shadow::SOFT`).

### Surfaces, transparency and scrims

| Token | Dark | Light | Now |
|---|---|---|---|
| `ground` over glass | `#202020` 0.18 | `#F3F3F3` 0.20 | `glass_washes`, moved by the "surface" slider |
| `content` over glass | `#141414` 0.22 on top | `#FFFFFF` 0.35 on top | same |
| `bar` over glass | `#2C2C2C` 0.55 | `#F9F9F9` 0.55 | `glass_bar_wash`, never under 0.40 |
| `float_glass` | `#000000` 0.28 | `#FFFFFF` 0.45 | `panel_fill` (`glass_watch.rs`) |
| `float_card` | `card_bg`, opaque | same | Cards drawn inside a window. The glass is behind the whole scene, so such a card cannot be frosted: opaque is the rule |
| `veil_floor` (new) | rises with the picture behind | same | Missing; see "Legibility" |
| `scrim_light` (new) | black 0.25 | same | Palette, quick jump, a dialog in its own window |
| `scrim_modal` (new) | black 0.35 | same | Every in-window dialog |
| `scrim_viewer` (new) | black 0.45 | same | Quick Look inside the window |
| `on_media` (new) | black 0.60, white text | same | Labels over pictures and video |

### Motion

| Token | Value | Used for | Now |
|---|---|---|---|
| `fast` | 120 ms, ease-out | Highlight glide, small fades, leaving | 110 to 140 |
| `base` | 160 ms, ease-out quint | Dialogs, menus, switch | 140, 160, 180 |
| `slow` | 240 ms, ease-out quint | Toasts, cards, a panel that slides | 200, 220, 240, 260 |
| `lens` | the engine's spring | The lens only | `crates/rf-glass/src/spring.rs` |

Nothing loops unless work is running. Values within 20 ms of a token need no edit. Animations off means the end state at once.

### States

| State | Rule for every control | Classic | Liquid |
|---|---|---|---|
| Hover | One step of fill; never a change of opacity | `hover` | `dropdown_fill(.., true)` |
| Pressed | A second step, so a click is seen | `pressed` | new `pressed_fill`: white 0.20 dark, black 0.14 light |
| Focus | 2 px ring in `text`, room for it reserved | `focus_ring` (new) | same ring, capsule-shaped |
| Selected | Neutral fill and accent bar; the lens for a current place | `selection` | lens or fill |
| Disabled | `opacity` 0.45, no hover, not a tab stop, `aria_disabled` | `DISABLED` (new) | same |
| Busy | The control keeps its size; its label says what runs | per view | same |

## Legibility

Calculated with the WCAG formula from the engine's own grade (`Look::regular`, default tint 50) and the washes above, for a flat
black or white picture behind. Blur, rim and saturation are left out, so these are estimates. Order: `text`, `text_secondary`,
`text_tertiary`. Target 4.5.

| Surface at default settings | Dark theme, white behind | Light theme, black behind |
|---|---|---|
| Sidebar and tabs | **2.6, 2.1, 1.8** | 10.4, 5.0, **4.2** |
| File list | **3.7, 2.8, 2.3** | 12.7, 5.5, **4.5** (just under) |
| Bar with its own wash | 5.9, **4.1, 3.1** | 13.7, 5.7, 4.6 |
| Popup | **3.4, 2.6, 2.2** | 12.6, 5.5, **4.5** (just under) |
| Popup, highlighted row | **2.9, 2.3, 1.9** | 11.2, 5.2, **4.3** |

- In the dark theme the sidebar's `text` falls under 4.5 once the picture is brighter than about 0.71 (of 1), its
  `text_secondary` from about 0.54. A white document behind a dark window is an ordinary case.
- With "tint" at 0 the light theme over a black picture gives about 1.1: not readable.

**`veil_floor`.** The engine already measures the brightness behind each glass at no GPU cost (`backdrop_luma`,
`crates/rf-glass/src/lib.rs:649`); only the Dock reads it. The app's veil becomes the larger of the user's wash and what
`text_secondary` needs for 4.5 at that brightness. At worst, in the dark theme: 0.64 over the ground and 0.66 for a popup with a
highlighted row. Over calm pictures nothing changes. The value needs a dead band and a 300 ms ease, as `dock/tone.rs` has.
The window keeps the user's theme: turning it light, as an island does, would change every icon and colour at once.

The brightness is a mean, so a white patch in a dark picture can still sit under a word. And `text_tertiary` cannot reach
4.5 at a sensible veil (0.82), so over glass it is drawn as `text_secondary`.

## Gaps, by screen and component

1. **Text over glass** is not readable in the dark theme over a bright picture: main window, sidebar, tabs, popups. See above.
2. **Focus that cannot be seen.**
   - Tab stops with no focus style: the drop-down in both looks, which also has no role (`select_box.rs:131-149`); the organizer
     (`organizer/editor.rs:485,499,527`, `organizer/preview.rs:155`); duplicates (`disk_dupes.rs:377`); custom commands in the bar
     (`workspace.rs:7890,7915`).
   - A classic switch that is off only goes from `text_secondary` to `text` on its 1 px border (`settings_view.rs:756-757`).
   - Conflict dialog buttons have no role or keyboard ring (`conflict_dialog.rs:347-366`); `prompt.rs` buttons have both.
3. **Controls whose edge does not show.** Liquid switch, light theme: the off track is 1.45:1 on its ground, and the white thumb 1.5 to 1.6 on the
   track. On the dark theme's fallback accent the white thumb is 1.8 (`liquid.rs:145-168`). The slider shares the thumb. 1.4.11 asks 3:1. Fix: an off
   track gets a 1 px `text_secondary` border (the classic switch has it) and the thumb a 1 px edge of black 0.50 (3.9 on a light ground,
   6.3 against the thumb on that accent).
4. **Reduced motion is not followed everywhere.** The toolkit's animations obey only its own flag, which one place sets, when a tab
   opens (`workspace.rs:3588`). Turning animations off therefore reaches dialogs at the next new tab. Processes without a tab
   never set it: DirectLook's fade (`look/window.rs:875`, own setting) and the update splash's endless bar (`update_splash.rs:55`).
5. **Meaning in literal colours.** They ignore light and dark, theme folders and contrast themes. Contrast on the light card: warning
   yellow 1.3 (`settings_view.rs:5500`), lock amber 2.0 (`prompt.rs` `LOCK_AMBER`), hash and compare green 1.9 (`hash_panel.rs:28`,
   `folder_view/compare.rs:385`), valid signature 2.5 (`properties_view.rs:1931`), always-on-device green 3.2 (`folder_view.rs:10296,10315`),
   command error text 4.0, and 3.3 dark (`quick_commands.rs:287`). `danger` replaces the last. The rest become `success` (light `#0F7B0F`, dark
   `#6CCB5F`) and `warning` (light `#9D5D00`, dark `#FCE100`), all 4.7 or more on window and card, always with an icon or word beside them.
6. **Shipped themes.** `text_tertiary` is under 4.5 on the window, content, card or sidebar in the dark part of 13 of the 15 own
   themes, lowest `smoke` (3.6 on its card), and in the light part of `charcoal`, `espresso`, `fjord`, `paper` and `sage` on the sidebar (4.35 to 4.45). `deep-tide` and `glacier`
   pass; `themes/zed` was not checked.
7. **Scrims are twelve literals in four strengths.** 0.25: `command_palette.rs:466`, `quick_jump.rs:597`, `prompt.rs:550`.
   0.30: bulk rename, `workspace.rs:12640`. 0.35: `prompt.rs:821`, `conflict_dialog.rs:446`, `torrent_choice.rs:364`, `prop_chooser.rs:229`,
   `recycle_settings_view.rs:305`, `organizer/editor.rs:912`, `organizer/preview.rs:414`. 0.45: `workspace.rs:12070`. The Recycle Bin's
   settings do not block the pointer (`occlude`) as the other dialogs do.
8. **Dialogs do not arrive alike.** `prompt`, conflict, organizer and Quick Look fade in; palette, quick jump, property chooser, torrent, Recycle Bin settings
   and bulk rename appear at once. Each builds its own card (the same six calls), so they drift: bulk rename has 12 px corners.
9. **Pressed is missing over glass.** The liquid drop-down has hover only (`select_box.rs:139`), the icon button fades to 0.8 opacity
   (`settings_view.rs:981`), and a menu row has no pressed look (`fluent_menu.rs:1657`).
10. **Hover by opacity** thins the accent instead of changing it: `addons_page.rs:1177`, `bench_view.rs:807`, `ferry.rs:820`, `prompt.rs:606`. The
    dialogs have the right helper, `dialog_colored_button`.
11. **Disabled has four strengths:** 0.40, 0.45, 0.50 and 0.55 (`look/viewers/compare.rs:475`, `bulk_rename.rs:329`, `disk_dupes.rs:378`,
    `dock_page.rs:1274`). A disabled liquid switch stays a tab stop (`liquid.rs:222`).
12. **Labels over pictures** use 0.55, 0.60 and 0.65 black (`folder_view.rs:6760,7097`, `look/window.rs:719`, `look/viewers/image.rs:706,722`).

### Coverage

| Screen | On glass today | Gaps above |
|---|---|---|
| Main window: sidebar, tabs, bars, status | Yes, lens on entry and tab | 1, 2 |
| File list, grid, columns; preview pane | Content veil | 1, 5, 12 |
| Settings | As the main window, liquid controls | 1, 2, 3, 5, 9 |
| Menus, drop-downs, flyouts, Status centre | Popup glass | 1, 2, 9 |
| Dialogs in the window | Opaque card | 2, 7, 8 |
| Dialog in its own window, Ferry, quick search | Panel glass | 1, 10 |
| Command palette, quick jump, suggestions, toasts | Opaque card | 7, 8 |
| Properties, HyperDownload | Window glass (`theme.rs` `window_glass`) | 1, 5 |
| DirectLook | None; Mica or Solid | 4, 12 |
| Open / Save window | Opaque on purpose (`Palette::matte`) | 2 |
| Dock, Start, Control Centre, switcher | Own glass and palette | Contrast themes do not reach them; own design pass |
| Organizer, add-ons, duplicates, speed test | Content veil | 2, 10, 11 |

The file list has empty, loading and error states (`folder_view.rs` `empty_state`, `SLOW_LOAD`). Other views need an audit of theirs.

## Limits

**Accessibility.** The floor is `product`'s to set; none is recorded. Until it is, this design aims at WCAG 2.2 AA: 4.5:1 text, 3:1
control edges, a visible ring on every tab stop.

- A contrast theme keeps the last word: opaque, no glass, no lens (`Palette::contrast`). New tokens need a value there.
- The liquid switch is 20 px high; the 24 px target rule needs 24 px of clickable height around it. The drawing need not grow.
- State is never told by colour, glass or motion alone.

**Performance**, from the engine's own rules (`crates/rf-glass/src/lib.rs`, "WHAT IT COSTS"):

- At most 60 pictures a second, 30 on battery, 20 for glass that is seen but not in front. No new token may raise these.
- One glass per window. No glass per row, card or button, and no new lens slot.
- A window at rest asks for no frames. `veil_floor` rides on the watch the window already has (every 500 ms) and asks for frames only while it eases.
- Glass starts some 25 ms after a popup opens; the popup paints its plain fill if it does not come (`glass_watch.rs`).
- Without borderless capture (all of Windows 10), a window with glass is missing from screen sharing and from screenshots other than
  the app's own (`CaptureMode::Affinity`, `reveal.rs`). So glass must stay a choice and not become the default.

## Increments

One pull request each, in this order. Each keeps Mica, Acrylic, Solid and Black unchanged unless it says otherwise.

| # | Change | Acceptance check | Look |
|---|---|---|---|
| 1 | Set the toolkit's reduce-motion flag when the setting is applied and at the start of every process that opens a window | Test on the value handed over; with animations off, a dialog opened without a new tab does not move | Dialog, DirectLook, splash with animations off |
| 2 | `focus_ring`, used first by the drop-down (with a role), then the other tab stops in gap 2 | A source test: every `tab_index(0)` in the touched files has a focus style | Tab through Settings, organizer and duplicates, light and dark, both looks; nothing shifts |
| 3 | `veil_floor` for popups, then the main window | Pure function: `text` and `text_secondary` reach 4.5 for brightness 0 to 1 in both themes; equals today's wash where that passes; no flicker inside the dead band | Dark window over a white page, over video, over half white and half black; the change must not be noticed as a blink |
| 4 | Liquid switch and slider: track border, thumb edge, disabled not a tab stop, 24 px target | Tests: 3:1 for edge against ground, and against thumb, in both themes | At 100, 125 and 150 percent; does the thumb still read as glass when held? |
| 5 | `success` and `warning`; replace the literals in gap 5 | Ratio test on card and window: 4.5 as text; contrast-theme value | Each place, light, dark and one theme folder |
| 6 | Scrim tokens and one shared dialog card (radius, border, shadow, entrance) for gaps 7 and 8 | Source test: no literal scrim outside `theme.rs`; Recycle Bin settings block the pointer | Every dialog once; small window; Escape and click outside still work |
| 7 | `pressed_fill`, `DISABLED` and no hover by opacity, gaps 9 to 11 | Tests: each step differs from the last by 0.04 or more | Click and hold each control over glass |
| 8 | `text_tertiary` of the 15 own themes, with new SHA-256 in `themes.json` | A test holds each of them to 4.5 on window, content, card and sidebar | Two themes on Solid and on glass |
| 9 | `micro` text and `RADIUS_XS`, only in views touched above | No fixed size under 11 px outside the Dock and the Explorer look | Windows text size 100 and 225 percent |

Increments 3, 4 and 5 change how things look, but as contrast fixes, so `AGENTS.md`'s rule asks no switch for them. Numbers above that are only taste (0.45, 0.60, 120 ms) may move by a step after a look without coming back here.

### Status of the increments

2026-12-22, written from source, tests and calculation. **No window was looked at**: every "Look" cell above is still owed. No spec
covers this. Checked: the `rf-app` library tests and all of `rf-glass`; `rf-app` type-checked for Linux (with stand-in C tools).

| # | State | Where | Differs from the plan, or open |
|---|---|---|---|
| 1 | Built, read only | `settings.rs` `follow_animations`: main start, a tab, a changed setting, DirectLook, Dock, update splash | No test: one line hands the value over. With "System", a change in Windows is read at the next tab or setting change. The splash's logo is an animated picture and still plays |
| 2 | Built, source test | `theme.rs` `Palette::focus_ring`, a ring *inside* the control's edge, so no room is reserved and no scrolling parent cuts it | `quick_commands.rs` keeps its 1 px ring. In the conflict dialog Enter on a focused button now presses that button |
| 3 | Built, tested as pure functions | `veil.rs`; the brightness per window in `glass.rs` `look_behind`; the grade from the engine, `rf_glass::graded` | Popups, main window, `WindowGlass` windows. Dead band 0.05 with the veil made for its worse end, so it starts a little earlier than "Legibility" says. A hovered or lens-marked sidebar row and an inactive tab are not part of the sum. Assumes "yes" to question 2 |
| 4 | Built, 3:1 tested | `liquid.rs` `switch_track_border`, `thumb_edge`, `SW_ROOM` | 3:1 holds on the two fallback accents; a user's own accent can be any colour |
| 5 | Built, tested on window, content and card | `Palette::success`, `Palette::warning`; the highlight in a contrast theme | Also the Status centre's and the transfer card's green. In the light part of our 15 themes they have 4.1 to 4.4 on the darkest surface. Compare marks and Git letters are a set of categories and keep their colours; so does the command error text (`quick_commands.rs`) |
| 6 | Built, source test | `theme.rs` `SCRIM_*`, `ON_MEDIA`, `Palette::float_card`, `arrive` | `occlude` also on both organizer dialogs. Quick Look has none yet |
| 7 | Built, tested | `liquid::pressed_fill`, `Palette::quiet_pressed`, `theme::DISABLED` | In the light theme a step over glass is 0.038 on the window's ground, not 0.04: the values of "States" were kept. Also the buttons of the picker, transfer card, Status centre, property chooser and Recycle Bin settings. Hover by opacity is left on links (`properties_view.rs`, `whats_new.rs`) and the round play buttons (`preview.rs`, `look/viewers/video.rs`) |
| 8 | Built, tested | `themes/*/theme.toml` (13), `themes.json` | Installed copies keep the old colours until the theme is installed again. `themes/zed` was not checked |
| 9 | Built, no test | `theme::micro`, `micro_box`, `RADIUS_XS` | `folder_view.rs` and `properties_view.rs` keep their literal 4 px |

## What cannot be judged without rendering

- Whether a veil of 0.64 still looks like glass, and the legibility of text over busy, high-contrast pictures.
- Whether the floating preview pane shows the list through itself: it lies over the list on `window_bg`, which is see-through on every
  material but Solid and Black (`workspace.rs:12109`). For the sidebar that slides out of the rail the code cuts the content away; here none was seen.
- The seam between opaque in-window cards and frosted popups seen side by side.
- Smoothness, GPU load and battery: the graph records no measurement of glass.

## Open questions for the owner

1. Should Liquid stay tied to the Glass material (assumed here), or also be offered over Mica and Solid? The second needs its own
   control colours and a setting, off by default.
2. May `veil_floor` go above the user's "surface" slider when the picture behind is bright? Assumed yes; otherwise low values stay unreadable.
3. Does the Dock join this design or keep its own? Assumed: keeps its own.
