---
id: expertise.local-state-files
tier: 2
kind: expertise
origin: project
title: local-state-files — when persisted-file expertise is in play, and what it composes
owns:
  - local-state-files.applicability
  - local-state-files.composition
requires:
peers:
  - crosscut.data-integrity
  - subsystem.core-data
composes:
libraries:
artifacts:
  - best-practices/local-state-files.md
  - data/local-state-files.md
load_when:
  - "settings file, state file, settings.toml, trusted.json, config directory, persisted settings"
  - "save settings, new settings field, serde default, unknown key, corrupt file, atomic write, temp file and rename, fsync"
  - "crates/rf-settings/src/merge.rs, **/settings.toml"
est_tokens: 520
---

# local-state-files — when this expertise is in play

## In play for

Any change that reads, writes or changes the shape of a TOML or JSON file the program keeps for
itself: `settings.toml`, the desktop layout, tags, organizer rules, bookmarks, dock pins, the guard's
state, Ferry's trust list and identity. There is no database.

## What goes wrong without it

- A read or parse failure becomes an empty default, and the next save writes that over the user's data.
- A field added without a default makes an older file fail to load.
- Two processes (the app and the dock) save whole structs, and the last one undoes the other's change.
- Two writers share one fixed temporary name.
- A rename is taken for durability: without a sync, a power cut can lose the new content.

## Composition

Nothing: this is a leaf expertise. Replacing the user's own files is `crosscut.data-integrity`.

## Version in play

`serde`, `serde_json` and `toml` have no page of their own; their pins are rows of
`libraries/index.md`.

## Depth

The rules and this project's stance, writer by writer → `best-practices/local-state-files.md` · which
file holds what, and its format → `data/local-state-files.md`
