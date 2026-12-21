---
id: expertise.gpui
tier: 2
kind: expertise
origin: project
title: gpui — when GPUI expertise is in play, and what it composes
owns:
  - gpui.applicability
  - gpui.composition
requires:
  - expertise.rust
peers:
  - subsystem.app-ui
composes:
libraries:
  - gpui
artifacts:
  - best-practices/gpui.md
load_when:
  - "gpui view, gpui window, gpui entity, gpui component, gpui kit, gpui fork, rf-gpui"
  - "background executor, foreground thread, ui thread, uniform_list, focus handle, keybinding, focus_next"
  - "render function, cx notify, accessibility role, aria label, screen reader"
est_tokens: 560
---

# gpui — when this expertise is in play

## In play for

Any window, view, dialog, menu or global in `crates/rf-app`, on Windows and Linux, and the settings
global in `crates/rf-settings`. The macOS app does not use GPUI.

## What goes wrong without it

- Code is written from memory of the crates.io GPUI. The project runs its own fork, whose differences
  are described in a `FORK.md` outside this tree.
- Disk, shell or network work on the foreground thread freezes every window.
- State changes without `cx.notify()` and the view stays stale; a dropped `Task` cancels at its next
  `.await`; an entity updated inside its own update panics, and a panic ends the program.
- `cargo update` moves the kit to a release that wants another gpui. The patch then goes unused with
  only a warning, and the fork's features disappear.

## Composition

Nothing: this is a leaf expertise. Colours, materials and mirroring belong to `subsystem.app-ui`.

## Version in play

The fork's revision and the kit's version: `libraries/gpui.md` §0.

## Depth

Pins, API used, sharp edges → `libraries/gpui.md` · the standard and this project's stance →
`best-practices/gpui.md`
