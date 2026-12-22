---
source-title: GPUI Kit 1.0.0 README, release notes, crate docs, accessibility testing note
source-url: https://github.com/longbridge/gpui-kit/releases/tag/v1.0.0 ; https://raw.githubusercontent.com/longbridge/gpui-kit/v1.0.0/README.md ; https://docs.rs/gpui-kit/1.0.0/gpui_kit/ ; https://docs.rs/gpui-component/1.0.0/gpui_component/
source-maintainer: Longbridge (longbridge/gpui-kit)
source-version-coverage: "gpui-kit / gpui-component 1.0.0 (1.1.0 noted for delta)"
retrieved: 2026-12-21
license: Apache-2.0 (code); CC BY 4.0 (documentation prose)
raw: withheld — the host's fetch returns a processed rendering, so no byte-level copy exists
reliability: official
---

# GPUI Kit 1.0.0 (gpui-kit, gpui-component, gpui-base)

## Pin facts
- `Cargo.lock`: `gpui-kit` 1.0.0 and `gpui-base` 1.0.0 from crates.io; `gpui-component` 1.0.0 from
  the project's git fork (the workspace manifest says it differs by a compatibility line). The fork was not retrieved.
- Published 2026-12-14, not yet yanked. 1.1.0 was published 2026-12-21. The manifest requirement
  `gpui-kit = "1.0.0"` is a caret range: `cargo update` can move to 1.x.
- Stability promise: the Kit's own API is semver from 1.0. GPUI stays 0.x; GPUI upgrades arrive in
  Kit minor releases. So `~1.0` is the way to take patches only.

## Layers and features
- `gpui_kit::*` = GPUI; `base` (unstyled behaviour and a11y primitives, always on); `component`
  (styled, default feature); `assets` (Lucide icons, default); `platform`.
- Default backend is official `gpui` 0.3.0. `gpui-fast` selects GPUI Fast; if any crate in the
  graph enables `gpui-pre`, upstream GPUI still compiles too.
- With `default-features = false`, list every layer used; `gpui-kit-assets` then needs `bundled` for icon data.

## Required setup
- `gpui_kit::init(cx)` once, before any component use and before opening windows.
- Open windows through the Kit's entry point; it mounts the base `Root` (overlay host for dialogs, etc.).
- `application().with_assets(gpui_kit::assets::Assets)`; without it component icons render blank.

## Breaking changes entering 1.0.0 (for code written against 0.x)
- `IconName` is `#[non_exhaustive]`.
- `Colorize::mix` weights `other` consistently (0.0 = self, 1.0 = other); old callers may need the factor inverted.
- `Sheet::title` requires `'static`.
- Behaviour changes with no signature change: read-only input undo history, pasted line breaks,
  scroll-on-focus. Re-test these.
- `ScrollWheelEvent` alias deprecated: use `ScrollEvent`.
- GPUI HTTP clients built for `gpui-pre` do not fit the official backend.

## Theme (from `theme/mod.rs` at 1.0.0)
- `ThemeMode` is Light or Dark only. `init` sets Light; follow the OS with
  `Theme::sync_system_appearance`.
- No high-contrast / Windows contrast theme handling in that module. An app that needs it must
  detect the OS setting and supply colours itself (see `desktop-ui-windows.md`).
- Defaults: `.SystemUIFont` 16px, mono 13px (Consolas on Windows), radius 6px.
- `focus_ring` defaults true and draws outside the element: a clipping ancestor can hide it.

## Accessibility and UI testing
- AccessKit-based; 1.0 added many names, roles and keyboard fixes. 1.1.0 adds `accessibility_id`
  to every labelled component (NOT in 1.0.0).
- `gpui_kit::driver` scripts real windows (debug builds only).
- Upstream's own practice: assert through the accessibility tree (role, label, value, focus,
  selection), re-read it after each state change (indexes go stale), use coordinates only as a
  fallback, never expose masked input as a value. The named text node itself must hold focus.

## 1.1.0 delta (not locked)
No breaking changes for 1.0 code. Multi-select in Table/List/Tree, TabBar reorder, IME commit on
blur, dialog Enter goes to the focused control, more input fixes; GPUI Fast 0.1.24.

## Advisories
No SECURITY.md and no published advisories on the repository (checked 2026-12-21).

## Not retrieved
Component-by-component API, the truncated tail of the 1.0.0 notes (GPUI Shell details) and the
theme user guide (URL tried returned 404).
