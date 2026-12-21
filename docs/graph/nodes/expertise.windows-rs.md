---
id: expertise.windows-rs
tier: 2
kind: expertise
origin: project
title: windows-rs — when windows-rs expertise is in play, and what it composes
owns:
  - windows-rs.applicability
  - windows-rs.composition
requires:
  - expertise.rust
peers:
  - expertise.windows-platform
composes:
libraries:
  - windows-rs
artifacts:
load_when:
  - "windows-rs, windows crate, windows-core, implement macro, com object in rust, raw com pointer"
  - "win32 call, winrt call, hresult, pcwstr, vtable, windows feature flag, windows-registry"
est_tokens: 520
---

# windows-rs — when this expertise is in play

## In play for

Rust code that calls Win32, COM or WinRT, or implements a COM interface: `rf-win`, `rf-glass`,
`rf-dialog`, `rf-elevate`, `rf-shellguard`, `rf-launcher`, `rustdecoder`, and smaller uses in the
shared crates.

## What goes wrong without it

- A raw interface pointer is released twice or never, because ownership of `from_raw`, `into_raw` and
  `as_raw` was guessed.
- An object with apartment-bound state is left agile, which is the macro's default.
- A `RefCell` borrow is held across a COM call; the shell calls back in, the second borrow panics, and
  the host process ends.
- Samples written for a newer major are pasted in; the COM rules changed between them.
- A Win32 feature is added in the wrong manifest: three crates keep feature lists of their own.

## Composition

Nothing: this is a leaf expertise. What Windows itself requires (apartments, loader lock, elevation,
pipes) is `expertise.windows-platform`.

## Version in play

`libraries/windows-rs.md` §0.

## Depth

Pins, ownership rules, API used, upgrade hazards → `libraries/windows-rs.md`. There is no
best-practices page: the platform standard is in `best-practices/windows-platform.md`, unsafe Rust in
`best-practices/rust.md`.
