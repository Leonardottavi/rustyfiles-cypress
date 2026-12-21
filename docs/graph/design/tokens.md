# Interface tokens

The tokens of the desktop interface as they are in the source on 2026-12-21. The code is the source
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
| `text_tertiary` | `#000000` 0.45 | `#FFFFFF` 0.46 | `#FFFFFF` 0.50 |
| `accent` | Windows accent, else `#005FB8` | Windows accent, else `#60CDFF` | as Dark |
| `accent_text` | `#FFFFFF` | `#000000` 0.90 | as Dark |
| `hover` | `#000000` 0.04 | `#FFFFFF` 0.06 | `#FFFFFF` 0.08 |
| `pressed` | `#000000` 0.07 | `#FFFFFF` 0.10 | `#FFFFFF` 0.12 |
| `selection` | `#000000` 0.06 | `#FFFFFF` 0.085 | `#FFFFFF` 0.11 |
| `selection_border` | accent 0.55 | accent 0.55 | as Dark |
| `tab_active` | `#FFFFFF` 0.70 | `#FFFFFF` 0.06 | `#FFFFFF` 0.08 |
| `danger` | `#C42B1C` | `#FF99A4` | as Dark |

- The accent is the colour chosen in Settings, else Windows' accent; it changes live.
- `Palette::for_window` then applies, in order: the Explorer look, the Solid material, the user's
  theme folder, and glass. Black skips the glass step but not the theme folder, so a theme can
  undo pure black.
- A theme folder may set the names in `themes.rs` `COLOR_KEYS`: the tokens above except `address_bg`
  and `toolbar_bg`, plus `address_bar_bg`. The user's guide is `docs/themes.md`.
- File-kind icon colours are in `kind_color`.
- gpui-component keeps its own theme. `apply_component_theme` aligns its selection, danger, popover
  and font, and keeps its background transparent so that the material shows.

## Contrast

Calculated on 2026-12-21 from the values above with the WCAG formula, on the opaque grounds the app
uses for the Solid material and for cards. Mica, Acrylic, glass and theme folders change the result
and were not measured. No test checks these ratios; the one contrast test in the code covers desktop
icon labels (`shell/desktop/label_shadow.rs`).

| Token | Light: window, card | Dark: window, card | Black: window, card |
|---|---|---|---|
| `text` | 16.0, 16.7 | 14.5, 12.5 | 21.0, 19.8 |
| `text_secondary` | 6.0, 6.1 | 8.6, 7.7 | 10.5, 10.3 |
| `text_tertiary` | **3.3, 3.3** | 4.5, **4.2** | 5.3, 5.3 |
| `accent` (fallback colour) | 5.7, 6.0 | 9.1, 7.8 | not calculated |
| `danger` | 5.1, 5.4 | 8.0, 6.9 | not calculated |

WCAG 1.4.3 asks 4.5:1 for normal text. `text_tertiary` misses it in the light theme and on dark
cards. `border` is between 1.2 and 1.4 to 1 everywhere, so a border alone does not reach the 3:1 that
1.4.11 asks of a control's needed boundary.

## Shape and size

| Token | Value |
|---|---|
| `RADIUS`, `RADIUS_SM` | 8 px, 6 px |
| `ROW_H` | 30 px |
| `TITLEBAR_H` | 40 px; 32 with "Compact window" |
| Address row | 48 px; 40 compact; 60 in the Explorer look |
| Command bar | 44 px; 38 compact; 48 in the Explorer look; or the user's height |
| Command button | 32 px; 28 when the bar is set to 36 |
| Selection bar | 3 px wide, 8 px from the row's top and bottom |

There is no spacing scale and no type scale in the project's code. Views use the toolkit's helpers
inline (`gap_2`, `text_xs`, `text_sm`).

## Type

- Family, first that applies: the theme folder's font, the user's font, Segoe UI (Explorer look with
  Explorer's measures), Segoe UI Variable Text, the system font.
- Size: a base of 16 px, scaled 75 to 125 percent by the user or the theme folder
  (`rf-settings` `text_rem`).

## Materials

- Window: Mica, Mica Alt, Acrylic, Solid or Glass (`BackdropPref`). Without system materials the
  window is opaque, except that the main window may keep Acrylic.
- Popups: Acrylic under `#2C2C2C` or `#F9F9F9` at 0.8; glass when opened from a glass window; opaque
  in Black (`popup_material`, `popup_fill`).
- Glass thins `window_bg` and `content_bg` by the user's surface value, and never lets `bar_bg` go
  below 0.40, so that a bar's text stays readable (`glass_washes`, `glass_bar_wash`).
