---
id: expertise.swift
tier: 2
kind: expertise
origin: project
title: swift — when Swift expertise is in play, and what it composes
owns:
  - swift.applicability
  - swift.composition
  - swift.testing-idiom
requires:
composes:
  - expertise.uniffi
libraries:
  - swift
artifacts:
  - best-practices/swift.md
load_when:
  - "swift code, swift concurrency, swift test, main actor, sendable, swift package"
  - "macos app, mac app, appkit, nsview, quick look, xctest, self test"
  - "*.swift"
est_tokens: 700
---

# swift — when this expertise is in play

## In play for

The native macOS app: AppKit code in `macos/Sources/RustyFiles/`, the package manifest
`macos/Package.swift`, and the build in `macos/build.sh`. The logic it shares with Windows stays in
Rust and arrives through `crates/rf-mac`.

## What goes wrong without it

- Blocking Rust or file calls run on the main thread and freeze the window.
- The compiler is trusted to catch data races. The package builds in the Swift 5 language mode, so
  the Swift 6 data-race errors are not enforced.
- A change is called verified from Windows. No CI job builds or tests the Mac app; it needs a Mac.
- Interface texts are written the Windows way. Mac texts are English-keyed `String(localized:)`,
  Windows texts are Turkish inside `t!`.

## Composition

- `expertise.uniffi` — when the task reaches the generated bindings, a type that crosses into Rust,
  or a Rust callback such as `FerryListener`.

## Testing idiom

- **Runner:** none for Swift. `macos/Package.swift` has no test target, and no file imports XCTest or
  Testing.
- **What stands in:** the app's own self-test, `macos/Sources/RustyFiles/SelfTest.swift`. Starting the
  app with `RF_SELFTEST` set runs it, prints `PASS`/`FAIL` lines and sets the exit code
  (discovered, not executed; in no script or workflow).
- **Inputs:** `SelfTest.run()` makes a scratch folder with generated files, drives the real
  copy, move, undo and list code, and checks each step with `check(_:_:)`.
- **Fixture:** those generated files; none is committed.
- **Shared logic** is tested in Rust, by the `#[test]`s inside `crates/rf-mac/src/`
  (`expertise.rust`).

## Version in play

Tools version, language mode and macOS floor: `libraries/swift.md` §0.

## Depth

Pins and API used → `libraries/swift.md` · the standard and this project's stance →
`best-practices/swift.md`
