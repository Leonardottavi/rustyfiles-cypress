# Requirements as observed

Reconstructed on 2026-12-21 from `README.md`, `AGENTS.md`, `PRIVACY.md` and
source. No requirements document existed. A line marked *claim* is the README's
statement and was not verified.

## Primary user

A person who manages files on a Windows PC, x64 or ARM64, and wants something
faster than File Explorer. Secondary: the same on macOS (beta) and Linux
(experimental packages). User research: not recorded.

## User problem (in their words)

Not recorded. The README's framing is waiting: "A file manager that never waits
on the disk."

## Desired outcome

Everyday file work without the interface freezing, and, for those who choose it,
without Explorer (`plans/objectives.md`).

## Current workaround

File Explorer, which the app runs beside unless the user turns on more.

## What it does today

| Capability | Owning node |
|---|---|
| tabs, dual pane, views, preview pane, tags, sessions, themes, 49 languages (*claim*) | `subsystem.app-ui` |
| copy, move, delete, undo, bulk rename, compare, disk usage, organizer rules | `subsystem.app-features`, `domain.file-management` |
| folder search, name index, quick search | `subsystem.app-features`, `subsystem.windows-integration` |
| DirectLook preview on Space, video and audio playback | `subsystem.app-features`, `subsystem.media` |
| archives as folders; conversion of pictures, sound, documents, tables, archives | `subsystem.core-data` |
| Ferry, sending files between devices on one network | `subsystem.core-data` |
| default file manager, Open/Save dialogs, Dock, desktop, Windows shell | `subsystem.windows-integration`, `subsystem.process-boundaries`, `domain.shell-integration` |
| updates, add-ons, theme store | `subsystem.app-features`, `subsystem.build-release` |
| macOS and Linux versions | `subsystem.cross-platform` |

## Success criteria (measurable)

No product target is recorded. The README publishes speeds (*claim*: a folder of
100,000 files in 0.1 s) from the app's own speed test. Speed limits asserted by
tests depend on the machine, and `AGENTS.md` forbids loosening them.

## Non-goals

- Telemetry, analytics, crash reporting, accounts (`PRIVACY.md`; its list of
  connections is incomplete, see `subsystem.app-features`).
- Mirroring the interface for right-to-left languages: "not yet" in the README.
- Others: not recorded.

## Constraints

- Nothing waits on the interface thread; a new setting is off by default and has
  a switch; no new dependency without asking (`AGENTS.md`).
- The code must compile for ARM64 Windows.
- Interface texts are written in Turkish with an English pair.
- MIT licence, and the dependency licences `deny.toml` allows.

## Risks

- The product runs with the user's real files: `crosscut.data-integrity`.
- It reads untrusted archives, media and network peers, and has a privileged
  helper: `crosscut.trust-boundaries`.
- Antivirus programs have flagged the installer (README, issue 1200).

## Roadmap (priorities beyond the first slice)

Not recorded in the tree. The README calls the macOS app a first beta, the Linux
port in progress, and the Dock, desktop and shell experimental.
