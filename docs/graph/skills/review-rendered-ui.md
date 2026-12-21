---
name: review-rendered-ui
description: Verify a visible change to the rustyfiles interface by opening the touched surfaces in a real window of a separate copy, in light and dark and at a wide and a narrow width, judging each against the design leaves, re-observing each fix, and recording what was looked at. Invoke when a UI change has only compiled or passed its Rust tests.
id: skill.review-rendered-ui
tier: 2
kind: skill
title: review-rendered-ui, a looked-at window as the evidence a UI change was seen
owns:
  - review-rendered-ui.render-matrix
  - review-rendered-ui.structural-defect-to-red
requires:
peers:
  - subsystem.app-ui
  - protocol.verify
  - protocol.test-first
load_when:
  - "look at the rendered ui before calling it done"
  - "screenshot every window in light and dark mode"
  - "tests pass but nobody has seen the render"
  - "visual review of the ui change"
prevents: A UI change is reported verified on Rust tests alone while the drawn window shows empty containers, a broken layout at one width, or text that cannot be read in one theme.
est_tokens: 1950
origin: corpus@12.0.0
---

# review-rendered-ui

> A UI change is not verified until someone has looked at it in a real window.
> Adapted on 2026-12-21 from the seed's web-page procedure to this GPUI desktop
> app. Written from the source and the runbooks; the procedure has not been run
> here yet.

## When to apply

- A visible change in `crates/rf-app` has only compiled and passed its tests.
- A UI change is about to be reported complete or put in a pull request.
  `AGENTS.md` ("Commits and the pull request's text") asks for a screenshot, and
  for a plain statement when the change was never run on a real window.

## The one rule: passing tests are not a looked-at window

The interface tests here check pure functions, and no `gpui::test` was found
(`subsystem.app-ui`). They can all pass while a window shows an empty panel, a
layout that breaks when narrow, or text lost against its background.

**There is no headless or automatic render harness in this repository.** A real
window on a Windows desktop is the only way to do this step. A session that
cannot open one reports the change as not looked at; it does not substitute a
test count.

## The procedure

### 1. Start a separate copy

- Run the block in `runbooks/local-development.md`, "Run". It sets
  `RUSTYFILES_CONFIG_DIR` to an empty folder and `RUSTYFILES_MULTI_INSTANCE=1`, so
  the user's settings and running copy stay out of it. The same section says what
  such a copy cannot show.
- Open it on a folder of made-up files, never the user's own: names and pictures
  end up in the screenshots.
- The window appears on the desktop of the person at the PC. Tell them first, and
  close only the process you started.

### 2. Look at every touched surface, in each theme and width

List the surfaces from the window map in `subsystem.app-ui` and the table in
`design/desktop-ui.md`, not from memory. Take each one the change draws on, and
each one that uses a component or token the change edits. A surface left out is
named in the record.

| Axis | Values |
|---|---|
| Theme | Light and Dark, chosen in the copy's own Settings. Add Black when a colour, material or token changed |
| Width, main window | wide: 1280 x 800, the size a new copy opens at; narrow: 320, the minimum on Windows (`crates/rf-app/src/lib.rs`) |
| Width, Settings | also just under 640, where the list of pages becomes a strip of icons (`settings_view.rs` `NAV_STRIP_BELOW`) |
| Direction | right-to-left (Arabic, Hebrew or Persian) when the layout changed |

Sizes are logical pixels. Other windows have limits of their own: use the
smallest and a large size that the window accepts.

These need more than the copy, so ask the owner first or record them as not
looked at:

- the Dock and the desktop shell, which draw over the real desktop;
- the Open/Save picker, which another program has to call;
- anything that needs the pipes between copies.

Screenshots go in `.agent-screenshots/`, which git ignores.
`tools/shot.ps1 -Out <file>` saves the main window of the first process named
`rustyfiles` it finds. With the user's own copy open it may capture that one, so
check what the picture shows. Do not use `tools/run-shot.ps1`: it sets no separate settings folder.

### 3. Judge each window against the design baseline

- `design/desktop-ui.md`: layout, components, states, keyboard and accessibility
  as they are.
- `design/tokens.md`: colours, sizes, type and contrast.
- `docs/design/<feature>.md` in the repository, when the feature has one.

The first two record what the source shows, not a target. A difference is either
a defect or an intended change, and an intended one updates the leaf in the same
change. Two traps:

- **An empty container is a defect until shown otherwise.** A real empty state
  has its own text (`design/desktop-ui.md`, "States"). A titled section with
  nothing under it is a defect to record.
- **Judge type weight only under the intended font.** The families are in
  `design/tokens.md`, "Type". A fallback without a bold face draws every weight
  the same.

Defects that were there before the change are reported, not fixed on the way
(`AGENTS.md`, "One change").

### 4. Reproduce each defect, fix it, look again

What you saw is the reproduction. Fix it, open the same surface at the same theme
and width, and see the defect gone (`test-first.known-bug`). Add a Rust test only
where `test-first.proportionate-checks` owes one, usually on the pure function
behind the layout, and see it fail before the fix. A wrong token or spacing value
is corrected and looked at again; it owes no test.

### 5. Record what was looked at

The verification record (`protocols/verify.md`) and the pull request say:

- the Windows version, the surfaces, themes and widths looked at;
- each defect and what became of it: fixed and looked at again, or left open;
- what was not looked at, and why.

A change whose record holds only test counts is reported as not seen on a real
window.

## Reference files

- `docs/graph/nodes/subsystem.app-ui.md`: the window map and the interface's
  sharp edges.
- `docs/graph/design/desktop-ui.md`, `docs/graph/design/tokens.md`: the baseline.
- `docs/graph/runbooks/local-development.md`: starting the copy, and what never
  to run as a test.
- `docs/graph/protocols/verify.md`: where the evidence is recorded.
- `docs/graph/protocols/test-first.md`: reproduction and the known-bug path.
