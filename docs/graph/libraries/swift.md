# Library: swift

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| Swift 6 toolchain, Swift 5 language mode | swift-tools-version 6.0, `swiftLanguageModes: [.v5]` | `macos/Package.swift` | the compiler release used for builds is not recorded; macOS floor 26.0 |

- **Name:** Swift, with Apple's AppKit, Quartz and CoreWLAN frameworks
- **Ecosystem:** Apple toolchain; no third-party Swift package
- **Registry / source:** https://www.swift.org
- **Lockfile / manifest line:** `macos/Package.swift`; the macOS floor also in `macos/Info.plist` and `macos/build.sh:9`
- **License:** not recorded
- **Maintenance signal:** not recorded
- **Last reviewed:** 2026-12-21 by docs-librarian

## 1. Role in this project

The whole interface of the macOS app, about 26,000 lines in `macos/Sources/RustyFiles/`. File logic
shared with Windows comes from Rust through UniFFI ([uniffi.md](uniffi.md)). Why AppKit and not GPUI on
the Mac: not recorded.

## 2. Install

A Mac with a Swift toolchain, a Rust toolchain and Python 3. Discovered, not executed:

```sh
macos/build.sh [debug|release]     # RF_UNIVERSAL=1 for Apple silicon and Intel
```

The script builds `rf-mac`, generates the bindings, runs `swift build`, then bundles and ad-hoc signs
`macos/build/rustyfiles.app`.

## 3. Used API surface

- SwiftPM: a C target `rf_macFFI` (the generated header) and the executable target `RustyFiles`, which
  links `librf_mac.a` by full path through `unsafeFlags`.
- AppKit, Quartz (Quick Look), CoreWLAN, CoreFoundation, iconv; also CryptoKit, UserNotifications and
  ServiceManagement.
- Concurrency: `@MainActor`, `Task.detached`, `MainActor.run`, `DispatchQueue`.

## 4. Project idioms

- Blocking work leaves the main thread and comes back to it:
  `Task.detached { let r = Result { try work() }; await MainActor.run { … } }`
  (`AddonsPage.swift`).
- Progress from a background callback: `DispatchQueue.main.async { MainActor.assumeIsolated { … } }`.
- State files are written with `options: .atomic` (`Bookmarks.swift:90`, `Organizer.swift:62`).
- Interface text is `String(localized:)` with the English text as the key.

## 5. Pitfalls and sharp edges

- 2026-12-21, language mode: the compiler does not enforce Swift 6 data-race errors here.
- 2026-12-21, generated files: `Sources/RustyFiles/Generated/` and `rf_macFFI/include/` are
  git-ignored. A fresh clone does not compile with `swift build` until `macos/build.sh` has made them.
- 2026-12-21, no CI: no workflow has a macOS job.
- 2026-12-21, translations: `macos/tools/l10n.py` keeps a hand list of integer interpolations; one
  that is missing gets the wrong key and loses its translation.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** not recorded
- **Known CVEs affecting this pin:** not audited
- **Watcher:** none recorded

## 8. Upgrade path

Moving the package to the Swift 6 language mode turns the unchecked concurrency annotations listed in
[best-practices/swift.md](../best-practices/swift.md) into work to be done first. No plan is recorded.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

- [Concurrency and testing](../sources/normalized/swift-concurrency-testing.md), retrieved 2026-12-21
- [API design](../sources/normalized/swift-api-design.md), retrieved 2026-12-21

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created from static reading; no build, no import smoke test.
