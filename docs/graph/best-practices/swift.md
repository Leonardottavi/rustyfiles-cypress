# Swift: the standard and this project's stance

Read statically on 2026-12-21; the Mac app was not built. Counts are text searches over
`macos/Sources/RustyFiles/`. Pins: [libraries/swift.md](../libraries/swift.md).

## The standard

From the [concurrency and testing guides](../sources/normalized/swift-concurrency-testing.md) and the
[API Design Guidelines](../sources/normalized/swift-api-design.md).

1. Prefer `let`, an actor or `@MainActor` to shared mutable state. Use `@unchecked Sendable` or
   `nonisolated(unsafe)` only where a lock or queue guards every access, and say which. The compiler
   checks neither.
2. `@preconcurrency` and `assumeIsolated` are temporary bridges.
3. State can change across an `await`; check it again afterwards. Cancellation is cooperative.
4. Resume a continuation exactly once.
5. Swift Testing ships with the Swift 6 toolchain and needs no package.
6. Names read clearly at the call site; every declaration has a one-line doc comment.

## Where this project stands

| Point | Stance | Evidence |
|---|---|---|
| 1 isolation | `@MainActor` is the norm (183 lines) | for example `AddonsPage.swift:5` |
| 1 unchecked escapes | 8 `@unchecked Sendable`, 7 `nonisolated(unsafe)`; whether each is guarded was not measured | `Ferry.swift:412`, `Transfers.swift:123`, `HyperDownload.swift:237`, `Draw.swift:13` |
| 2 bridges | 75 `assumeIsolated`, mostly inside `DispatchQueue.main.async`; 2 files with `@preconcurrency` | `AddonsPage.swift:38`, `FileListController.swift:50` |
| 4 continuations | none used | search for `withCheckedContinuation` |
| 5 tests | no test target; the self-test stands in | `SelfTest.swift` |

## Departures

- **Swift 5 language mode on a Swift 6 toolchain** (`macos/Package.swift`): data-race errors are not
  enforced. No reason is recorded.
- **No automated check of any kind** for the Mac app in CI, and no Swift linter or formatter
  configuration was found.

## What was not measured

Point 3; point 6; main-thread blocking; AppKit accessibility (only five lines set an accessibility
property or label); whether the self-test passes.
