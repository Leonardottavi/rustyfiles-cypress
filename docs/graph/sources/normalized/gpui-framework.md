---
source-title: GPUI 0.3.0 guides and API docs
source-url: https://gpui.rs/docs/ ; https://docs.rs/gpui/0.3.0/gpui/
source-maintainer: Zed Industries (zed-industries/gpui)
source-version-coverage: "gpui 0.3.0 (docs.rs is version-pinned; gpui.rs guides are unversioned, read 2026-12-21)"
retrieved: 2026-12-21
license: Apache-2.0
raw: withheld — the host's fetch returns a processed rendering, so no byte-level copy exists
reliability: official
---

# GPUI 0.3.0

## Pin caveat (read first)
`Cargo.lock` resolves `gpui` 0.3.0 from a git fork (rev `95d23998`), not from crates.io. The fork
and its FORK.md were NOT retrieved (fetching them would have put a project identifier in a
request). Everything below describes upstream; confirm against the fork's source before relying on
behaviour, especially on Windows, drag and drop, scrolling and window chrome.

## Status and versioning
- Pre-1.0; releases may break API. No MSRV promise (tracks latest stable).
- A `0.x` minor is incompatible with another. Upgrade `gpui` and `gpui_platform` together; two
  copies give two distinct `App` types (`cargo tree -d`).
- Upstream now lives in its own repository (`zed-industries/gpui`), not inside the Zed repo.

## Entities and state
- `entity.read` / `read_with` to read; `update` gives `&mut T` + `Context<T>`; `update_in` adds `Window`.
- `update` does not redraw by itself: call `cx.notify()`. `cx.emit` does not replace `notify`
  (observers and event subscribers are separate).
- Do NOT read/update an entity through its handle inside its own update (also indirectly): panic.
- Observe/subscribe callbacks run after the outermost update. Dropping the `Subscription`
  unregisters; `.detach()` keeps it while both entities live.
- Use `WeakEntity` for back references; two strong handles to each other leak.

## Async
- `cx.spawn` runs on the foreground (UI) thread; `cx.background_spawn` needs `Send + 'static`.
- Dropping a `Task` cancels it only at an `.await`; synchronous work runs to completion and side
  effects are not undone. Store the task, await it, or `.detach()` (`detach_and_log_err` for Results).
- Do NOT do blocking I/O, heavy computation or `thread::sleep` on the foreground thread.
  Wait with `cx.background_executor().timer(d).await`.

## Focus, actions, keys
- One focused element per window. `FocusHandle` + `.track_focus(&h)`; `.on_action` only fires on the
  focus path; `cx.on_action` is the global fallback.
- `.key_context("X")` scopes bindings; it neither focuses nor registers a handler. Deepest context
  wins, then the later binding.
- Bubble handlers stop propagation by default (`cx.propagate()` to pass on); capture handlers continue.
- GPUI does NOT bind Tab: bind Tab/Shift-Tab to `window.focus_next/prev`. Order: `.tab_stop(true)` + `.tab_index`.
- Two elements tracking one handle: the last in the frame receives actions. A focused handle no
  longer rendered falls back to the root. `dispatch_action` skips key contexts.
- `on_focus`/`on_blur` are exact-handle only; use `on_focus_in`/`out` for descendants.

## Lists
- `uniform_list(id, count, range_builder)` renders only visible rows; needs equal-height items in a
  container with hidden y-overflow and fixed or max height.

## Accessibility (AccessKit; UI Automation on Windows)
- `.id()` alone exposes nothing: set `.role(..)`; name with `.aria_label`; state with
  `.aria_toggled`, `.aria_numeric_value`, etc.
- IDs unique per frame and stable across frames. Do NOT derive IDs from labels, values or row
  positions in reorderable lists.
- `text!` IDs come from the call site: in loops give `id =` or a parent with a stable id;
  `Text::new_inaccessible` when the parent already names it.
- AT requests arrive as `AccessibleAction` (not a key-binding `Action`): `.on_click` covers click,
  `.on_a11y_action` the rest.
- A role adds no keyboard behaviour or focus. Contrast, text size, motion and keyboard support are
  separate work. Test with Narrator on Windows; support differs per platform.
- Custom elements with several nodes: `Element::a11y_synthetic_children`.

## Testing
- `#[gpui::test]` with the `test-support` dev-feature. `TestAppContext` (no window),
  `VisualTestContext` (window). Detached tasks need `run_until_parked()`; time needs
  `executor().advance_clock` (the visual context may jump to the next timer by itself).
- `ITERATIONS=`/`SEED=` sweep schedules. "Parking forbidden" means a real I/O wait: fake it.
- `simulate_*` does not exercise native input or screen readers. Leak checks do nothing without
  `leak-detection` / `GPUI_LEAK_DETECTION=1`.

## Windows platform
- MSVC tools + Windows SDK; renderer is Direct3D 11, text DirectWrite. Release builds compile
  shaders with `fxc.exe` (`GPUI_FXC_PATH` if not found). Test on the oldest Windows you support.
- `WindowAppearance` has only Light/VibrantLight/Dark/VibrantDark: no contrast-theme variant.
  The retrieved guides say nothing about Windows contrast themes.

## Migrations (page headed "Unreleased": applies to a release after 0.3.0 as far as it says)
Notable for a future bump: `scoped` executor removed; screen capture removed; Windows window bounds
become visible-frame bounds (saved bounds need adjusting); credential keys change.

## Advisories
No security policy and no published advisories on the upstream repository (checked 2026-12-21);
a web search found no RustSec entry for `gpui`. Absence of a report, not proof of safety.
