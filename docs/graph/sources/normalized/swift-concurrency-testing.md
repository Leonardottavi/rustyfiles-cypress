---
source-title: Swift 6 Concurrency Migration Guide; TSPL Concurrency; swift-testing README and XCTest migration
source-url: https://github.com/swiftlang/swift-migration-guide/tree/main/Guide.docc (MigrationGuide, CommonProblems, IncrementalAdoption, RuntimeBehavior) ; https://github.com/swiftlang/swift-book/blob/main/TSPL.docc/LanguageGuide/Concurrency.md ; https://github.com/swiftlang/swift-testing (README.md, Testing.docc/MigratingFromXCTest.md)
source-maintainer: Swift project (swiftlang)
source-version-coverage: "Swift 6 toolchain; read from the main branches on 2026-12-21, not a release tag"
retrieved: 2026-12-21
license: see source (Apache-2.0 expected for swiftlang repos; not checked)
raw: withheld — WebFetch returned summaries, no whole files held
reliability: official
---

# Swift concurrency and testing

## What this project pins
`macos/Package.swift`: tools version 6.0, **`swiftLanguageModes: [.v5]`**, macOS 26.0, no test
target. So this is a Swift 6 compiler building in Swift 5 mode: Swift 6 data-race errors are not
enforced. Language mode is chosen per target and is separate from compiler version.

## Model
- Suspension happens only at `await`; code between awaits is not interrupted on its actor. State can
  change across an `await` (actor reentrancy follows from this), so re-check it afterwards.
- Cancellation is cooperative: `Task.checkCancellation()` / `Task.isCancelled`.
- `Task {}` inherits actor isolation, priority and task-locals; `Task.detached` inherits none.
- Public structs are not implicitly `Sendable`.

## Fixes, in preference order
- Mutable global: make it `let`, or isolate to a global actor (`@MainActor`).
- Crossing isolation: `Sendable` conformance, `sending`, or keep the caller on the same actor.
- `deinit` is non-isolated: capture the values needed in a `Task`; never capture `self`.

## Do not
- Do not reach for `nonisolated(unsafe)` or `@unchecked Sendable` unless a lock or queue guards
  every access; document which. The compiler checks neither.
- Do not leave `@preconcurrency` in place: in Swift 5 mode on an import it silences diagnostics.
- Do not resume a continuation zero times (task hangs) or twice (crash).
- A callback from unannotated code needs `@Sendable` if it crosses isolation; missing it can
  compile and then crash at runtime.
- `assumeIsolated` is a temporary bridge that hides the isolation requirement from callers. Its
  runtime-trap behaviour was not confirmed from a retrieved source.
- Do not add thousands of tasks to a group at once; feed it with a bounded window.

## Testing
- Swift Testing ships with the Swift 6 toolchain: `import Testing`, `@Test`, `#expect`,
  `try #require` (stops that test). No package dependency needed.
- Tests run in parallel by default; `@Suite(.serialized)` for shared state.
- XCTest and Testing may coexist in a file, but assertions from one library inside the other's test
  report according to an interop mode; do not rely on it.

## Gap
No retrieved page covers strict-concurrency checking settings for Swift 5 mode (URL tried: 404).
CI workflows show no macOS runner (a grep, not a full read), so nothing here is machine-checked.
