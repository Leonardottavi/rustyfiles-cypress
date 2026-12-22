# Library: gpui

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| gpui 0.x | 0.3.0, git `gelenmedya/rf-gpui` rev `95d23998b9da22d534b9f6d49574acea7cf2dfb6` | `crates/rf-app`, `crates/rf-settings` | the project's fork, patched over crates.io (`Cargo.toml` `[patch.crates-io]`) |
| gpui-component 1.x | 1.0.0, same git revision | through `gpui-kit` | patched with one line the newer GPUI needs |
| gpui-kit 1.x | 1.0.0, crates.io (with `gpui-base`, `gpui-kit-assets` 1.0.0) | `crates/rf-app`, `crates/rf-settings` | the manifest asks for `1.0.0`, a caret range |

- **Name:** GPUI, with GPUI Kit
- **Ecosystem:** Cargo
- **Registry / source:** fork https://github.com/gelenmedya/rf-gpui; upstream https://github.com/zed-industries/gpui and https://github.com/longbridge/gpui-kit
- **Lockfile / manifest line:** `Cargo.toml:34`, `Cargo.toml:228`; `crates/rf-app/Cargo.toml:62` pins `gpui_platform_windows = "=0.3.0"`
- **License:** Apache-2.0 upstream; the fork's licence file was not read
- **Maintenance signal:** upstream kit 1.0.0 published 2026-12-14, 1.1.0 on 2026-12-21
- **Last reviewed:** 2026-12-21 by docs-librarian

**The fork was not retrieved.** Everything below that is not cited to this tree describes upstream
0.3.0. Check the fork's source and its `FORK.md` before relying on Windows, drag and drop, scrolling or
window behaviour.

## 1. Role in this project

The interface framework of the Windows and Linux app. The fork adds drawing on demand, drag and drop
effects, a hybrid renderer and a fast start (`crates/rf-app/src/lib.rs`, comment on `fork_tests`).

## 2. Install

Cargo fetches it. `.cargo/config.toml` makes Cargo use the git command line. Upstream needs the MSVC
tools, the Windows SDK and `fxc.exe` for release builds.

## 3. Used API surface

- Start: `gpui_kit::application().with_assets(..).run(..)`, then `gpui_kit::init(cx)`
  (`crates/rf-app/src/lib.rs`, near line 1680).
- Fork entry points: `gpui_platform_windows::dnd_hint`, `gpui_platform_windows::hybrid`.
- State: globals (`cx.set_global`, for example `settings::Settings`), entities, `WeakEntity`,
  `observe`, `subscribe`.
- Async: `cx.spawn`, `cx.background_spawn`, `cx.background_executor()`.
- Views: `uniform_list`, `FocusHandle` with `track_focus`, `key_context`, `tab_index`, `role`,
  `aria_label`.

## 4. Project idioms

- Slow work runs on the background executor; the result comes back in a `cx.spawn` task that updates
  the entity and calls `cx.notify()`.
- Logic a test should cover is a pure function beside the view.
- Accessibility descriptions are built only while `window.is_a11y_active()`
  (`crates/rf-app/src/folder_view.rs:2971`).
- `RUSTYFILES_TRACE_STALL` logs every block of the interface thread over 50 ms
  (`crates/rf-app/src/ui_stall.rs`).

## 5. Pitfalls and sharp edges

- 2026-12-21, the patch can go unused: if the kit moves to a release that wants another gpui, Cargo
  only warns and builds the registry's crate. The test
  `the_lock_file_has_one_window_layer_and_it_is_our_fork` (`crates/rf-app/src/lib.rs`) guards this. Move
  every gpui crate to one revision together.
- 2026-12-21, debug stack: a debug build overflows on its first frame without the 8 MB stack that
  `crates/rf-app/build.rs` `debug_stack` links in (issue 3304).
- 2026-12-21, Mica: `apply_component_theme` must keep the component root's background transparent
  (`crates/rf-app/src/settings.rs:206`).
- 2026-12-21, shortcuts: a binding fires before the input sees the key; the `!Input` context is
  what protects typing (`crates/rf-app/src/actions.rs:222`, issue 1031).
- 2026-12-21, contrast themes: neither upstream GPUI nor gpui-component 1.0.0 handles Windows
  contrast themes; the fork was not read. Since 2026-12-22 the app gives the toolkit the theme's colours
  itself (`wear_contrast` in `crates/rf-app/src/theme.rs`), after every change of the toolkit's theme.
- 2026-12-22, manifest: the app links its own copy of GPUI's Windows manifest with `longPathAware` added
  (`crates/rf-app/assets/rustyfiles.manifest`, `rustyfiles.rc`), language neutral so that it wins over GPUI's
  id 1. When the GPUI pin moves, compare the copy with `crates/gpui_platform_windows/resources/gpui.manifest.xml`
  of the fork; nothing checks this. At the present pin only that one line differs.
- 2026-12-21, two GPUIs in the lock: `gpui-fast*` packages come in through `gpui-kit`
  (`gpui-fast-platform`, `gpui-fast-web`). Whether they are compiled for the app is not recorded.
- 2026-12-21, stale name: `README.md:578` names the fork `gpui-pre-windows`; the manifest uses `rf-gpui`.

## 6. Deprecations in this version

`ScrollWheelEvent` is a deprecated alias of `ScrollEvent` in kit 1.0.0. Use in this tree: not checked.

## 7. Security

- **Advisory feed:** RustSec; neither upstream has a security policy
- **Known CVEs affecting this pin:** none found on 2026-12-21 (a web search, not `cargo audit`)
- **Watcher:** `cargo-deny` on pull requests; whether it covers a git fork is not recorded

## 8. Upgrade path

- **Previous pin we ran:** not recorded
- **Next pin we are watching:** kit 1.1.0, no breaking change stated; it adds `accessibility_id` to every
  labelled component. GPUI after 0.3.0 changes Windows window bounds, so saved bounds need adjusting.

## 9. Performance & cost notes

Not measured in this pass.

## 10. References

- [GPUI 0.3.0](../sources/normalized/gpui-framework.md), retrieved 2026-12-21
- [GPUI Kit 1.0.0](../sources/normalized/gpui-kit-1.0.md), retrieved 2026-12-21

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created from static reading; no build, no import smoke test.
