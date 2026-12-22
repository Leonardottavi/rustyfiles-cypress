---
id: subsystem.settings
tier: 2
kind: subsystem
title: settings — rf-settings, the program's one Settings struct, its defaults, file and Settings pages
repo: crates/rf-settings
owns:
  - settings.new-setting-rules
  - settings.write-rule
  - settings.load-rules
requires:
peers:
  - subsystem.app-ui
  - subsystem.interface-texts
  - subsystem.app-features
  - crosscut.data-integrity
  - expertise.local-state-files
artifacts:
  - data/local-state-files.md
load_when:
  - "rf-settings"
  - "setting, program setting, toggle setting, app setting, settings switch, option in settings"
  - "setting for the dock, dock setting, setting for DirectLook"
  - "settings page, settings row, settings reset, settings export"
  - "settings stored, settings saved, settings location, settings database"
  - "settings file, settings migration, settings merge, default value of a setting, where does this setting come from"
est_tokens: 650
---

# settings

## What this is

`rf-settings` holds the values, defaults and file of every setting. What a change does in the program is
in `crates/rf-app/src/settings.rs`; the pages are `settings_view.rs`, `settings_nav.rs` and
`settings_rows.rs` beside it.

## What you must know

**A new setting**, in order:
1. A field on `Settings` (`rf-settings/src/lib.rs:1171`) and its value in `Default for Settings`
   (`impl Default`). It is off by default unless it fixes something, and has its own switch (`AGENTS.md`).
2. A place on a page, or an entry in a keep list: the test `every_field_is_on_a_page_or_kept_or_named`
   in `settings_reset.rs` fails otherwise.
3. Its texts, by `subsystem.interface-texts`.
4. A field that says something private about the user goes into `KEEP_PRIVATE` (`settings_reset.rs`)
   and `PRIVATE_KEYS` (`settings_transfer.rs`), which keep it out of reset and export.

**A change** goes through `settings::update` (`crates/rf-app/src/settings.rs:265`): it applies at once and
is saved off the interface thread.

**Saving writes a diff.** `save` (`rf-settings/src/lib.rs:3506`, `merge.rs`) writes only what this process
changed since it read the file, over what the file holds now. Other writers' keys and unknown keys
survive, and a process that changed nothing writes nothing. A mutex across processes guards it; after a
wait of 3 s it saves without the mutex (`merge.rs:282-290`). Never write the whole struct.

**Loading.** One bad value falls back to its default and the rest are kept (`parse_lenient`, `:3405`).
Only a TOML syntax error sets the file aside. One-time changes of old values are in `migrate` (`:3310`).

## Sharp edges

From static reading on 2026-12-21, not reproduced.

- A default-valued key may be left out of the file, and the merge reads a vanished key as a removal.
- `Appearance` refuses unknown fields (`appearance.rs:10`) while `Settings` ignores them. An older build
  rejects a theme bundle with a new key, and reads a saved `before_bundle` that has one as unset. The value
  stays in the file unless that build changes it (from the merge rule, not tried).
- On Linux this crate sees `rf-linux` under the name `rf_win` (`src/lib.rs:5`).

## Where the code is

`crates/rf-settings/src/{lib,merge,appearance,dock_parts,quick_command,size_pref}.rs`;
`crates/rf-app/src/settings*.rs`.

## Leaves

- `data/local-state-files.md`: load when reading, writing or changing any persisted file.

## Neighbours

- `subsystem.app-ui`: drawing a row, a page or a switch.
- `subsystem.app-features`: when the setting changes what an action does.
- `crosscut.data-integrity`: `decisions/adr-0008-settings-merge-save.md` and what a saved state promises.
- `expertise.local-state-files`: the general rules for writing a state file.
