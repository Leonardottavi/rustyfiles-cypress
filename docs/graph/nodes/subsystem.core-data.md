---
id: subsystem.core-data
tier: 2
kind: subsystem
title: core-data — the shared crates for rules, archives, Ferry, settings, translation and conversion
repo: crates/rf-core
owns:
  - core-data.menu
  - core-data.crate-map
  - core-data.settings-write-rule
  - core-data.archive-options
  - core-data.translator-wiring
  - core-data.converter-rules
requires:
peers:
  - crosscut.data-integrity
  - crosscut.trust-boundaries
  - domain.file-management
  - subsystem.app-features
  - subsystem.cross-platform
  - subsystem.media
  - expertise.local-state-files
libraries:
  - quinn
  - rustls
  - mdns-sd
  - zip
  - sevenz-rust2
  - image
artifacts:
  - data/local-state-files.md
  - api/nearby-protocol.md
load_when:
  - "editing crates/rf-core/**, crates/rf-archive/**, crates/rf-nearby/**, crates/rf-settings/**, crates/rf-i18n/**, crates/rf-convert/**"
  - "rf-core, rf-archive, rf-nearby, rf-settings, rf-i18n, rf-convert"
  - "new setting, add a setting, add a new setting, settings file, settings migration, settings merge, default value"
  - "archive extract, create zip, 7z, rar, tar, iso, archive password, extraction limit"
  - "Ferry, nearby transfer, pairing code, trusted devices, device identity"
  - "translation lookup, locale fallback, translator, interface language"
  - "convert a file, picture conversion, audio conversion, document conversion, table conversion"
  - "bulk rename rules, folder organizer rules, sort order, name filter, colour tags"
est_tokens: 1100
---

# core-data

## What this is

Six library crates with the platform-independent rules and formats. The
Windows app uses all of them; `rf-core`, `rf-archive` and `rf-nearby` are also
compiled into the macOS app. Effects on the operating system belong in
`rf-win`, not here.

## What you must know

| Crate | Holds | Start at |
|---|---|---|
| `rf-core` | listing model, sort, filter, rename plan, organizer plan, tags, compare, text loading, iCalendar, desktop model | `src/lib.rs:3-32` |
| `rf-archive` | list, extract, create, edit archives | `src/lib.rs:747,1167,1214,1929`, `src/edit.rs` |
| `rf-nearby` | Ferry: discovery, pairing, transfer, speed test | `src/lib.rs:189` `Nearby::start` |
| `rf-settings` | the one `Settings` struct, load, migrate, save | `src/lib.rs:1169,3249,3309,3505` |
| `rf-i18n` | `t!`, language choice, locale data | `src/lib.rs:236,369,478` |
| `rf-convert` | pictures, audio, documents, tables, text | `src/lib.rs:162,260` |

- **Settings are saved as a diff.** `save` writes only what this process
  changed since it read the file, over what the file holds now; other writers'
  keys and unknown keys survive, and a process that changed nothing writes
  nothing (`rf-settings/src/lib.rs:3505`, `src/merge.rs`). A cross-process
  mutex guards it; after a 3 s wait it saves without the mutex
  (`merge.rs:282-290`).
- **A new setting** needs its value in `Default for Settings`
  (`rf-settings/src/lib.rs:2424`). Whether it may default to on is an
  `AGENTS.md` rule.
- **Extraction never overwrites** unless `Taken::Replace` is chosen
  (`rf-archive/src/lib.rs:152-215`). `Options::max_bytes` is the bomb limit
  and `None` means no limit (`:133`); previews made without the user asking
  pass one (`crates/rf-app/src/archive_view.rs:713-750`).
- **Password errors** `PasswordError` and `Cancelled` are found by
  `downcast_ref` (`rf-archive/src/lib.rs:91-120`), also by the macOS bridge.
- **RAR** is read by the project's own engine and created only through an
  installed WinRAR (`rf-archive/src/winrar.rs`).
- **Ferry is off by default** (`rf-settings/src/lib.rs:2885`). Any certificate
  is accepted at the TLS layer; meaning comes from the fingerprint or the user.
- **The converter never replaces a file** (`rf-convert/src/lib.rs:367`
  `write_new`). Audio decoding runs in a helper process because release builds
  abort on panic; video work is in `rf-win`.
- **Texts.** The Turkish source text is the key; lookup falls back locale →
  English → Turkish (`rf-i18n/src/lib.rs:360-380`).

## Leaves

- `data/local-state-files.md`: load when reading, writing or changing any persisted file
- `api/nearby-protocol.md`: load when changing what Ferry sends or accepts

## Sharp edges

From static reading on 2026-12-21, not reproduced:

- `rf-nearby/src/trust.rs:29`: a corrupt `trusted.json` loads as an empty list
  and the next add overwrites it. `identity.rs:24`: if either identity file
  fails to read, a new identity replaces both, which breaks every pairing.
- `max_bytes` is held in a thread-local (`rf-archive/src/lib.rs:1183`): worker
  threads need it handed over.
- The RAR password is visible in the process list (`winrar.rs:126`).
- The translator must be installed per crate: `rf-i18n` wires only `rf-core`;
  the app wires `rf-win` and `rf-archive` (`crates/rf-app/src/i18n.rs:9-10`)
  and `rf-mac` wires its own. A new crate with texts needs the same step.
- Changing a Turkish source text orphans its entry in every locale. Dynamic
  texts match on their shape (`rf-i18n/src/lib.rs:412-440`).
- `rf-i18n` reads `rf-app/src/i18n_en.rs` and `rf-app/locales` by path: moving
  either breaks its build.
- `rf-settings` sees `rf-linux` under the name `rf_win` on Linux
  (`src/lib.rs:5`).
- The header of `rf-archive/src/lib.rs` says "Windows-only"; the crate has
  non-Windows code and the macOS app uses it.

Most `rf-core` modules and the bodies of the archive and converter readers were
surveyed by module docs and symbols, not read in full.

## Where the code is

`crates/{rf-core,rf-archive,rf-nearby,rf-settings,rf-i18n,rf-convert}`; property
tests in `rf-core/tests/`, model-checking proofs in `rf-core/src/proofs.rs`,
Ferry loopback tests in `rf-nearby/tests/`.

## Neighbours

- `crosscut.data-integrity`: when a change writes, replaces or extracts user files.
- `crosscut.trust-boundaries`: when input comes from an archive, a peer or the network.
- `subsystem.app-features`: the callers, and what a settings change does.
- `subsystem.cross-platform`: when a public item of a shared crate changes.
- `subsystem.media`: `rf-jxl`, used by the converter, and video playback.
- `expertise.local-state-files`: when a persisted format changes.
- `domain.file-management`: vocabulary and invariants of file operations.
