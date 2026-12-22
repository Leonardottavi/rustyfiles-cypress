---
id: subsystem.cross-platform
tier: 2
kind: subsystem
title: cross-platform — the macOS app, its Rust bridge, and the Linux platform layer
repo: macos
owns:
  - cross-platform.macos-structure
  - cross-platform.linux-structure
  - cross-platform.shared-type-rule
  - cross-platform.verification-gap
requires:
peers:
  - expertise.swift
  - expertise.uniffi
  - expertise.russh
  - subsystem.core-data
  - subsystem.archives
  - subsystem.ferry
  - subsystem.interface-texts
  - subsystem.windows-integration
  - subsystem.build-release
  - crosscut.data-integrity
libraries:
  - uniffi
  - swift
load_when:
  - "rf-linux, packaging linux"
  - "macOS app, Mac app, Mac build, AppKit, Swift, rf-mac, UniFFI bridge, Quick Look, dmg"
  - "Linux port, Wayland, deb, rpm, AppImage, freedesktop, GVfs, udisks"
  - "change a public type in a shared crate, does this break the Mac build"
est_tokens: 820
---

# cross-platform

## What this is

Two products beside the Windows app. macOS is a native Swift/AppKit app
(`macos/`) over a Rust bridge (`crates/rf-mac`). Linux has no app of its own: it
is `rf-app` with `crates/rf-linux` in the place of `rf-win`.

## What you must know

**Shared types.** The Windows workspace never compiles `rf-mac`, so a changed
public item in `rf-core`, `rf-archive` or `rf-nearby` needs a search of
`crates/rf-mac` (`AGENTS.md`, "Layout"). In the same way an `rf_win::` item used
by `rf-app` needs its twin in `rf-linux`: the crate is aliased,
`extern crate rf_linux as rf_win` (`crates/rf-app/src/lib.rs:3-4`), with no
trait to enforce the match.

**macOS**

- Start: `macos/Sources/RustyFiles/main.swift` (state query, then the updater,
  then `NSApplication`), then `AppDelegate.swift:13`.
- The bridge exports objects and records with UniFFI
  (`crates/rf-mac/src/lib.rs:17`). Listing stays in Rust and the table asks for
  one row at a time (`:112`, `:195`). Calls block: keep them off the main
  thread.
- Organizer rules cross as JSON strings (`rf-mac/src/organize.rs`), mirrored by
  hand in `Organizer.swift:12-25`; the compiler does not check the pair.
- Settings are in `UserDefaults`, apart from the Windows settings file; other
  files are listed in `data/local-state-files.md`.
- `rf-mac` is its own workspace with its own `Cargo.lock`.

**Linux**

- `rf-linux/src/platform.rs` holds the real implementations and `stubs.rs` the
  no-ops for Windows-only modules; `rf-app/src/linux_stubs.rs` does the same
  inside the app.
- Some sources of `rf-win` are compiled in by path, so editing them changes
  Linux: the table is in `subsystem.windows-integration`.
- Trash, thumbnails, default application and autostart follow the freedesktop
  specifications; drives come from the kernel and udev, mounts through
  `udisksctl` and `gio`.

**What nothing checks.** No workflow builds or tests the Swift app or
`rf-mac`. On Linux, CI checks and tests `rf-linux`, but the `rf-app` check may
fail without failing the run (`.github/workflows/ci.yml:88-104`). Neither can be
verified from a Windows host: record the gate as absent. Whether either builds
at the current commit is not recorded.

## Sharp edges

From static reading on 2026-12-21, not reproduced:

- A stub can answer without doing anything: `rf-linux`
  `single_instance::acquire` always says primary; the real hand-over is
  `handover::acquire` (`platform.rs:3646`).
- The packaged desktop entry has no `MimeType` and is not named after the app
  id `com.rustyfiles.linux`, which the default-manager code looks for
  (`packaging/linux/rustyfiles.desktop`, `stubs.rs:284`).
- `crates/rf-mac/Cargo.lock` holds a `serde_json` inside two RustSec advisories
  fixed in the root lock; CI's dependency check runs on the root manifest.
- `RF_ADDONS_MANIFEST` redirects the Mac add-on list, and so the trusted
  hashes, in release builds (`Addons.swift:49-52`).
- Mounting a disk image accepts any licence agreement by itself
  (`Archives.swift:117-120`).
- `rf-mac` reports its own crate version, not the product's
  (`rf-mac/src/lib.rs:528`).
- Accessibility on the Mac is sparse, and right-to-left layout is not handled.

## Where the code is

`macos/Sources/RustyFiles`, `macos/build.sh`, `macos/tools/`, `crates/rf-mac`,
`crates/rf-linux`, `packaging/linux`.

## Neighbours

- `expertise.swift`, `expertise.uniffi`: for the Mac app and its bridge.
- `expertise.russh`: when the SFTP code shared with Linux changes.
- `subsystem.core-data`, `subsystem.archives`, `subsystem.ferry`,
  `subsystem.windows-integration`: the shared sources.
- `subsystem.interface-texts`: how texts are keyed on each system.
- `subsystem.build-release`: packages, signing and the manual Mac release.
- `crosscut.data-integrity`: before changing `Transfers.swift` or `rf-linux/src/ops.rs`.
