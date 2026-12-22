---
status: draft
status_date: 2026-12-22
owner: architect
---

# SPEC-0002: the Dock on the left edge

## 0. Metadata
- **Identifier:** SPEC-0002-dock-left-edge
- **Date:** 2026-12-22
- **Contract form:** kinds
- **Trust path:** no
- **Sign-offs:** product [ ] · architect [x] · tester [ ] · security [ ]

## 1. Summary
The Dock stands at the bottom or the right edge today. It can also stand at the left: the mirror image of the right one, its middle island centred on the edge's height, the Start island at the top and the status island at the bottom.

## 2. Scope and decisions
- **In:** every monitor's dock, its reserved band, auto-hide, thin dock, backdrop, menus, panels, previews, tips and Settings.
- **Out:** the top edge; anything the right dock does not have (window titles, "apps on the left", Start in the middle, panels that grow from an island); text and app pictures are never mirrored.
- **D1 Two directions, not one.** `layout::edge_axes` is used today both to reach the dock's own axes (along the edge, outward) and to come back, which works only because the right edge's swap is its own inverse. For the left edge no swap that keeps top-to-bottom order is. So `edge_axes` keeps the way in and a new `from_edge_axes` is the way out; every call is sorted into one of the two (§8). Bottom and Right give the numbers they give now.
- **D2 One home for a point.** Hand-written `(y, x)` swaps become `edge_point`, and the window-local ones a helper beside it. `DockEdge::is_vertical()` replaces `== DockEdge::Right` where the question is only "vertical?".
- **D3** The setting `dock_position` gains the value `left`; the switch "Dock on the right edge" becomes a dropdown. An older version reads `left` as Bottom (`parse_lenient`).
- Both are reversible.

## 3. User-facing behavior
1. Settings › Dock › General › "Dock position": Bottom, Left, Right (`Control::Pick`). The Dock moves at once, without a restart.
2. Menus, panels, previews and tips open to the right of the Dock; icons grow to the right; running marks stand between the icon and the left screen edge.
3. Auto-hide slides to the left and comes back when the pointer rests on the left screen edge.
4. The island pages and rows of Settings are named "top" and "bottom" as with the right dock.
5. **States.** Full, thin, hidden, full screen, empty middle island and reserved or floating are those of the right dock.
6. **Keyboard.** The dropdown takes Tab, arrows, Enter and Esc like the other dropdowns of the page. Keys inside the Dock, its menus and the Start panel do not change.

## 4. Functional contracts

### Contract: DOCK_LEFT_MIRRORS_RIGHT
- **Given** a monitor, work area, scale, sizes and islands, **when** the islands, windows, gaps, panels and pop-ups are placed on Left, **then** each rectangle is the one of Right with the mirrored work area, mirrored on the monitor's vertical middle line, to the pixel; the middle island is centred on the work area's height
- **Check:** test

### Contract: DOCK_AXES_ROUND_TRIP
- **Given** any rectangle, negative coordinates included, and any edge, **when** it goes through `edge_axes` and `from_edge_axes`, **then** it is unchanged, and `edge_point` puts a point in the changed rectangle exactly when it was in the original (both ends of the half-open range)
- **Check:** test

### Contract: DOCK_LEFT_BAND
- **Given** the Dock on Left with "reserve space" on, **when** the band is registered with Explorer (`ABE_LEFT`), set by the taskbar hider, or set with no shell, **then** the work area loses exactly the band at its left; releasing it or changing the edge gives the old one back
- **Check:** test

### Contract: DOCK_LEFT_BAND_RECOGNISED
- **Given** a vertical band while the edge changes or another program's toolbar is there, **when** `DockSystem::placement_area` decides whose edge it is, **then** a band whose centre is left of the monitor's is Left, else Right (today every tall band is Right)
- **Check:** test

### Contract: DOCK_LEFT_POINTER
- **Given** the Dock on Left, **when** the pointer moves, clicks, drags an icon, a tray icon or a status button, or drops files, **then** the hit, the magnified icon and the drop place are the ones drawn under it
- **Check:** run — `cargo run -p rf-app --bin rustyfiles` on a real screen: hover the first and last icon, reorder one, move a tray icon, drop a file on an app

### Contract: DOCK_LEFT_AUTOHIDE
- **Given** auto-hide on, **when** the Dock hides and is called back, **then** it leaves over the left edge and returns from it; with a monitor to the left it goes at once instead of crossing it (`slide_enters_other`)
- **Check:** test

### Contract: DOCK_LEFT_DRAWN
- **Given** the Dock on Left, full, thin and with each backdrop, **when** it is drawn, **then** glass, icons, bounce, marks, labels, highlight and the backdrop's inner border stand mirrored and nothing is cut off
- **Check:** review — pending (screenshots beside the right dock, light and dark, 100 % and 150 %)

### Contract: DOCK_OTHER_EDGES_UNCHANGED
- **Given** the Dock at the bottom or the right, **when** this change is in, **then** every existing dock test passes without an edited expectation, and a file without `dock_position` still gives Bottom
- **Check:** run — `cargo test -p rf-win -p rf-app -p rf-shellguard`

### Declared values

| Value | Kind | Where |
|---|---|---|
| `left` | setting value | `rf-settings` `DockPosition::Left` |
| "Dock position", "Bottom", "Left", "Right" with Turkish sources | labels | `dock_page.rs`, `i18n_en.rs` |
- **Check:** run — `cargo test -p rf-app dock_page`

## 7. Failure modes
| Trigger | Response |
|---|---|
| Explorer's own taskbar is at the left | the Dock stands beside it, as the right dock does (the granted band and work area decide) |
| Explorer refuses the band | the Dock floats and the retry of `band.rs` runs, unchanged |
| A panel is wider than the room right of the Dock | it is narrowed to the work area (`place_on_edge`) |
| The Dock or Explorer restarts with the band held | the hider's written-down work area is put back, unchanged |
| A missed edge branch | the compiler stops every exhaustive `match`; `==`, `!=` and swaps are only in §8, so the reviewer walks that list |

## 8. Every place that branches on the edge
"M" = needs its own mirrored arm. "V" = same as Right, ask `is_vertical`. "D" = sort `edge_axes` calls by direction (D1).

| File | Where |
|---|---|
| `rf-shellguard/src/tbwork.rs` | M: `DockEdge`, `monitor_less_band_on`, `dock_edge_on`. `plan_edge_bands_on` (:282) already handles any other edge |
| `rf-win/src/dock/layout.rs` | M/D: `edge_axes`, `islands_on_edge`, `islands_sized_on_edge` (V :262, :265), `placements_on_edge`, `growth_room_on_edge` (in only), `placement_area_on_edge` |
| `rf-win/src/dock/band.rs`, `gaps.rs` | D: `apply_on` (`in_effect` compares inside the axes); `between`, `under` |
| `rf-win/src/dock/system.rs` | M: `placement_area` (:490), `untrim_autohidden`, `RealBar::query` and `set_pos` (`ABE_LEFT`); `band_missing` in only |
| `rf-win/src/dock/zoomwatch.rs` | M: `work_bottom` (:342) becomes the axes' bottom of the work area; :384 in only |
| `rf-win/src/dock/panel.rs`, `preview.rs` | M: `place_on_edge`, `clear_of_islands`; `beside_icon` takes the glass and the edge, not its left side |
| `rf-win/src/dock/band_backdrop.rs` | M: `band_rect`, `render_solid_pixels_themed` (border and gradient). V: `progressive_wipe_clips`, `pill_wipe_effects`, `blur_under_weights`, `merge_bar_frame` |
| `rf-win/src/shellhost/workarea.rs`, `taskbar_hide.rs`; `rf-shellguard/src/tbctl.rs` | pass the edge through; no branch |
| `rf-settings/src/lib.rs` | `DockPosition` and `edge()`; `DOCK_ON_RIGHT` (:2937) becomes "dock is vertical" |
| `rf-linux/src/stubs.rs` | has `Left`; needs `is_vertical` |
| `rf-app/src/dock/host.rs` | M: `lowered_on_edge`, `slide_offset`, margin index :341 (Left: 2), pointer :2308. V: :504, :541, `vertical` (:585), :643, :1022, :1074, :1529, :1571, :1792, :2291. D: :465, :514, :549, :556, :563, :625, :641, :655, :1025, :1086, :1265 to :1277, :1451, :2307 |
| `rf-app/src/dock/middle.rs` | M: points :727, :751, :783, :1075, :1296; `physical` (:1624) and margins (:1669); `.right(...)` of separator, icon and mark (:1851, :2096, :2162); bounce and plate offsets (:2077, :2088); fill and drop hint (:2201, :2213). V: :928, :1081, :1320, :1676, :1809, :1817, :2235, :2260. D: :884, :912 |
| `rf-app/src/dock/left.rs`, `right.rs` | M: points :365; :336, :344, :581; mark :834. D: `right.rs` :327, :639, :683, :685. Other `vertical` uses: V |
| `rf-app/src/dock/thin.rs` | M: pointer :605. D: :279, :459 (in only). `titles_wanted` stays Bottom only |
| `rf-app/src/dock/tray_strip.rs` | M: drop :1032 to :1036. D: :528, :587. Other `vertical` uses: V |
| `rf-app/src/dock/app_menu.rs`, `island_menu.rs`, `hover_preview.rs`, `tray_tip.rs` | M: the inner edge handed to `beside_icon` (Left: `glass.right`) at `app_menu.rs` :177, :190, :249, :287; `island_menu.rs` :422, :492; `hover_preview.rs` :335; `tray_tip.rs` :259; pointer `hover_preview.rs` :419 |
| `rf-app/src/dock/sys_menu.rs`, `panel.rs`, `grow_host.rs` | V: `room_of`; :238, :633; :385 |
| `rf-app/src/dock/band_backdrop.rs` | V: `inset_start_rect` |
| `rf-app/src/shell/live.rs`, `shell/taskbar_hide.rs` | D: :334, :335; `EDGE` passes through |
| `rf-app/src/dock_page.rs`, `settings.rs`, `settings_nav.rs` | row :285 becomes the dropdown; `title_at`, :481, `shown_name` and `settings.rs` :74 also count Left |

Line numbers are of 2026-12-22. HyperIsland asks no edge and stands over the middle glass for Right too: unchanged.

## 9. Acceptance criteria
- [ ] AC-1: the left dock is the right dock's mirror image at 100 % and 150 %, on a primary and a secondary monitor — maps to DOCK_LEFT_MIRRORS_RIGHT, DOCK_LEFT_DRAWN
- [ ] AC-2: a maximised window starts where the Dock's band ends, and gets the whole width back when the Dock is turned off or moved — maps to DOCK_LEFT_BAND, DOCK_LEFT_BAND_RECOGNISED
- [ ] AC-3: every menu, panel, preview and tip opens to the right and inside the work area — maps to DOCK_LEFT_MIRRORS_RIGHT
- [ ] AC-4: clicks, drags and auto-hide act where the Dock is drawn — maps to DOCK_LEFT_POINTER, DOCK_LEFT_AUTOHIDE, DOCK_AXES_ROUND_TRIP
- [ ] AC-5: bottom and right docks are as before — maps to DOCK_OTHER_EDGES_UNCHANGED

## 10. Test design (proposed; the tester confirms)
| Risk (what breaks, for whom) | Test (file::name, lowest level) | Covers | Origin | Status |
|---|---|---|---|---|
| Islands or panels off screen for left-dock users; one property covers every placement and scale | crates/rf-win/src/dock/layout.rs::left_is_the_mirror_of_right | DOCK_LEFT_MIRRORS_RIGHT, DOCK_AXES_ROUND_TRIP | design | green |
| Pop-ups open over the Dock or off screen | crates/rf-win/src/dock/panel.rs::left_panels_mirror_right_ones | DOCK_LEFT_MIRRORS_RIGHT | design | green |
| Windows' work area stays cut on the wrong side | crates/rf-shellguard/src/tbwork.rs::a_left_band_is_cut_from_the_left | DOCK_LEFT_BAND | design | green |
| The Dock jumps to the far edge while changing sides (needs the choice as a pure function) | crates/rf-win/src/dock/system.rs::a_tall_band_belongs_to_its_nearer_edge | DOCK_LEFT_BAND_RECOGNISED | design | green |
| The Dock slides across the neighbouring monitor; extends the existing slide tests | crates/rf-app/src/dock/host.rs::a_left_dock_slides_left | DOCK_LEFT_AUTOHIDE | design | green |

## 11. Open questions
None.

## 12. Changelog
- 2026-12-22 — created in `draft`.
