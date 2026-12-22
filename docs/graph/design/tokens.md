# Interface tokens

The tokens of the desktop interface as they are in the source on 2026-12-22. The code is the source
of truth: `crates/rf-app/src/theme.rs`, and `settings.rs` for type. Change a value there first, then
here. How the tokens are used: [`desktop-ui.md`](desktop-ui.md).

## Colour

Values are `#RRGGBB` with the opacity after it. "clear" is fully transparent.

| Token | Light | Dark | Black |
|---|---|---|---|
| `window_bg` | `#F3F3F3` 0.30 | `#202020` 0.40 | `#000000` |
| `content_bg` | `#FFFFFF` 0.50 | `#141414` 0.45 | `#000000` |
| `titlebar_bg`, `sidebar_bg`, `address_bg`, `toolbar_bg`, `bar_bg` | clear | clear | clear |
| `card_bg` | `#F9F9F9` | `#2C2C2C` | `#0A0A0A` |
| `tile_bg` | `#FFFFFF` 0.70 | `#FFFFFF` 0.0512 | `#FFFFFF` 0.04 |
| `tile_hover` | `#F9F9F9` 0.50 | `#FFFFFF` 0.0837 | `#FFFFFF` 0.08 |
| `border` | `#000000` 0.07 | `#FFFFFF` 0.08 | `#FFFFFF` 0.14 |
| `divider` | `#000000` 0.07 | `#FFFFFF` 0.07 | `#FFFFFF` 0.12 |
| `text` | `#000000` 0.90 | `#FFFFFF` 0.94 | `#FFFFFF` |
| `text_secondary` | `#000000` 0.62 | `#FFFFFF` 0.70 | `#FFFFFF` 0.72 |
| `text_tertiary` | `#000000` 0.56 | `#FFFFFF` 0.54 | `#FFFFFF` 0.50 |
| `accent` | Windows accent, else `#005FB8` | Windows accent, else `#60CDFF` | as Dark |
| `accent_text` | `#FFFFFF` | `#000000` 0.90 | as Dark |
| `hover` | `#000000` 0.04 | `#FFFFFF` 0.06 | `#FFFFFF` 0.08 |
| `pressed` | `#000000` 0.07 | `#FFFFFF` 0.10 | `#FFFFFF` 0.12 |
| `selection` | `#000000` 0.06 | `#FFFFFF` 0.085 | `#FFFFFF` 0.11 |
| `selection_border` | accent 0.55 | accent 0.55 | as Dark |
| `tab_active` | `#FFFFFF` 0.70 | `#FFFFFF` 0.06 | `#FFFFFF` 0.08 |
| `danger` | `#C42B1C` | `#FF99A4` | as Dark |
| `success` | `#0F7B0F` | `#6CCB5F` | as Dark |
| `warning` | `#9D5D00` | `#FCE100` | as Dark |

- The accent is the colour chosen in Settings, else Windows' accent; it changes live.
- `Palette::for_window` then applies, in order: the Explorer look, the Solid material, the user's
  theme folder, and glass. Black skips the glass step but not the theme folder, so a theme can
  undo pure black. A Windows contrast theme replaces all of it with Windows' colours (`Palette::contrast`).
- A theme folder may set the names in `themes.rs` `COLOR_KEYS`: the tokens above except `address_bg`
  and `toolbar_bg`, plus `address_bar_bg`. The user's guide is `docs/themes.md`.
- A theme folder cannot set `success` or `warning`; a contrast theme gives both Windows' highlight colour. Use them with
  an icon or a word beside them.
- File-kind icon colours are in `kind_color`.
- gpui-component keeps its own theme. `apply_component_theme` aligns its selection, danger, popover
  and font, and keeps its background transparent so that the material shows.

## Contrast

Calculated on 2026-12-21, and on 2026-12-22 for `text_tertiary`, from the values above with the WCAG formula, on the opaque grounds the app
uses for the Solid material and for cards. Mica, Acrylic, glass and theme folders change the result
and were not measured. A test in `theme.rs` holds `text_tertiary` to 4.5:1 on the window, on cards and on a
hovered row, a second holds `success` and `warning`, a third checks the four contrast themes of Windows 11. The other ratios have no test.

| Token | Light: window, card | Dark: window, card | Black: window, card |
|---|---|---|---|
| `text` | 16.0, 16.7 | 14.5, 12.5 | 21.0, 19.8 |
| `text_secondary` | 6.0, 6.1 | 8.6, 7.7 | 10.5, 10.3 |
| `text_tertiary` | 4.8, 4.9 | 5.7, 5.2 | 5.3, 5.3 |
| `accent` (fallback colour) | 5.7, 6.0 | 9.1, 7.8 | not calculated |
| `danger` | 5.1, 5.4 | 8.0, 6.9 | not calculated |
| `success` | 4.9, 5.2 | 8.0, 6.9 | 10.3, 9.8 |
| `warning` | 4.7, 5.0 | 12.3, 10.6 | 15.9, 15.0 |

In the light part of the 15 own themes `success` and `warning` reach only 4.1 to 4.4 on the darkest surface. The 15 themes'
`text_tertiary` is held to 4.5 by a test; installed copies keep the old colour until installed again. `themes/zed` was not checked.

WCAG 1.4.3 asks 4.5:1 for normal text, and every text token meets it here. `border` is between 1.2 and 1.4 to 1 everywhere, so a border alone does not reach the 3:1 that
1.4.11 asks of a control's needed boundary.

## Shape and size

| Token | Value |
|---|---|
| `RADIUS`, `RADIUS_SM`, `RADIUS_XS` | 8 px, 6 px, 4 px (inside a control) |
| `ROW_H` | 30 px |
| `TITLEBAR_H` | 40 px; 32 with "Compact window" |
| Address row | 48 px; 40 compact; 60 in the Explorer look |
| Command bar | 44 px; 38 compact; 48 in the Explorer look; or the user's height |
| Command button | 32 px; 28 when the bar is set to 36 |
| Selection bar | 3 px wide, 8 px from the row's top and bottom |

## Layers and states

| Token (`theme.rs`, or as named) | Value | Used for |
|---|---|---|
| `SCRIM_LIGHT`, `SCRIM_MODAL`, `SCRIM_VIEWER` | black 0.25, 0.35, 0.45 | Under a palette or a dialog with its own window; an in-window dialog; Quick Look |
| `ON_MEDIA` | black 0.60 | Under a white label on a picture or video |
| `Palette::float_card`, `arrive` | `card_bg`, `RADIUS`, 1 px border, `shadow_lg`; 160 ms ease-out | Cards that float in the window, and how they appear |
| `Palette::focus_ring` | 2 px in `text`, inside the edge | A focused control |
| `Palette::quiet_pressed`; `pressed_fill` (`liquid.rs`) | `text` at 0.18; white 0.20 dark, black 0.14 light | A held quiet button; a held control over glass |
| `DISABLED` | opacity 0.45 | A control that cannot be used: no hover, no tab stop |

A source test keeps literal scrims out of the views. The plan behind these: [`liquid-ui-2.md`](liquid-ui-2.md).

There is no spacing scale and no full type scale in the project's code; `micro()` (11 px times the text scale) is the smallest text. Views use the toolkit's helpers
inline (`gap_2`, `text_xs`, `text_sm`).

## Type

- Family, first that applies: the theme folder's font, the user's font, Segoe UI (Explorer look with
  Explorer's measures), Segoe UI Variable Text, the system font.
- Size: a base of 16 px, scaled 75 to 125 percent by the user or the theme folder, times Windows' "Text
  size" (`rf-settings` `text_rem`).

## Materials

- Window: Mica, Mica Alt, Acrylic, Solid or Glass (`BackdropPref`). Without system materials the
  window is opaque, except that the main window may keep Acrylic.
- Popups: Acrylic under `#2C2C2C` or `#F9F9F9` at 0.8; glass when opened from a glass window; opaque
  in Black (`popup_material`, `popup_fill`).
- Glass thins `window_bg` and `content_bg` by the user's surface value, and never lets `bar_bg` go
  below 0.40, so that a bar's text stays readable (`glass_washes`, `glass_bar_wash`). `veil.rs` then raises these and the popup's fill
  above the user's value where the picture behind needs it for 4.5:1.
