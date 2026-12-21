---
id: expertise.windows-platform
tier: 2
kind: expertise
origin: project
title: windows-platform — when Windows platform expertise is in play, and what it composes
owns:
  - windows-platform.applicability
  - windows-platform.composition
requires:
peers:
  - expertise.windows-rs
  - domain.shell-integration
  - crosscut.trust-boundaries
composes:
libraries:
artifacts:
  - best-practices/windows-platform.md
  - architecture/windows-platform.md
load_when:
  - "com apartment, sta thread, loader lock, dllmain, in-process dll, dll loading, dll search path"
  - "named pipe, pipe security, uac, elevation, elevated helper, scheduled task, integrity level, per-user com, hkcu registration"
  - "windows on arm, arm64 windows, windows 10 behaviour, windows 11 behaviour"
est_tokens: 560
---

# windows-platform — when this expertise is in play

## In play for

Code whose correctness depends on a rule of Windows itself: the dialog DLL loaded into other programs
(`crates/rf-dialog`), the elevated helper (`crates/rf-elevate`), the shell guard
(`crates/rf-shellguard`), the pipes and shell threads in `crates/rf-win`, on x64 and ARM64.

## What goes wrong without it

- A shell call runs on the wrong apartment or an unpumped thread and hangs.
- Work under the loader lock, or a panic, takes down the program that loaded the DLL.
- A pipe is created without its first-instance flag, remote-client refusal or an explicit descriptor,
  and another process answers in its place.
- A security argument rests on the UAC prompt, which Microsoft does not treat as a boundary.
- A per-user COM registration is expected to work inside elevated programs.

## Composition

Nothing: this is a leaf expertise. The binding crate is `expertise.windows-rs`. File operations, verbs,
the dialog contract and shell replacement are `domain.shell-integration`.

## Version in play

Windows 10 and 11, x64 and ARM64. The lowest supported Windows build is `not recorded` here.

## Depth

The platform's rules and this project's stance → `best-practices/windows-platform.md` · how the
processes are arranged → `architecture/windows-platform.md`
