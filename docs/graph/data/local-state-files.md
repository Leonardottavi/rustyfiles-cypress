---
status: open
status_date: 2026-12-21
owner: project owner
---

# Local state files

Owner: `subsystem.settings`. Practice for these files:
`best-practices/local-state-files.md`. Read from source on 2026-12-21; no file
was opened on a real machine. Short paths are under `crates/`.

## Where they live

| Directory | Resolved as | Source |
|---|---|---|
| settings folder | `RUSTYFILES_CONFIG_DIR`, else the portable copy's `data` folder, else `%APPDATA%\rustyfiles` | `rf-settings/src/lib.rs:3559` `app_dir` |
| local data folder | the same first two, else `%LOCALAPPDATA%\rustyfiles` | `rf-settings/src/lib.rs:3547` `local_data_dir` |

With `RUSTYFILES_CONFIG_DIR` set, both are one folder. The variable also turns
off update checks and some registry repair (`rf-app/src/installer.rs:609`,
`rf-app/src/lib.rs:1451`), so a test copy does not behave exactly like an
installed one.

## Settings folder

| File | Holds | Format and version | Source |
|---|---|---|---|
| `settings.toml` | all settings | TOML, no version; per-field defaults plus one-time migrations | `rf-settings/src/lib.rs:3173,3310` |
| `directlook.toml` | DirectLook settings | TOML | `rf-app/src/look/config.rs:89` |
| `organizer.json` | folder rules | JSON `version: 1`; a newer or broken file is renamed aside | `rf-core/src/organize/store.rs:12,62` |
| `desktop-layout.json` | own desktop's layout | JSON `version: 1`; a newer file is left alone and the store blocked | `rf-core/src/desktop/store.rs:32,269` |
| `shell-state.json` | shared by shell guard and host | JSON version 1, at most 256 KiB; unknown keys kept, corrupt renamed, newer never rewritten. `fallback_told` marks a fall-back the user has read | `rf-shellguard/src/statefile.rs` |
| `shell-menu\*.mark`, `shell-menu\off` | which process is asking menu handlers; `off` leaves them out | one byte while a query runs, else empty; `off` is empty (SPEC-0003) | `rf-win/src/menu_guard.rs` |
| `tags.json` | colour tags by path | JSON | `rf-core/src/tags.rs:233`, `rf-app/src/tags.rs:12` |
| `bookmarks.json`, `arrivals.json` | bookmarks bar, sidebar data | JSON | `rf-app/src/bookmarks.rs:55`, `places.rs:370` |
| `layouts.json`, `folder-columns.json` | view per folder | JSON | `rf-app/src/layouts.rs:170,272` |
| `folder_history.json` | visited folders | JSON | `rf-app/src/folder_history.rs:18` |
| `quicksearch.json`, `quicksearch-picks.json` | recents, learned picks | JSON | `rf-app/src/quick_search.rs:443,574` |
| `dock-pins.json`, `dock-recents.json`, `start-pins.json`, `tray-order.json` | Dock state | JSON | `rf-win/src/dock/`, paths in `rf-app/src/dock/` |
| `ferry\cert.der`, `ferry\key.der` | Ferry identity | DER | `rf-nearby/src/identity.rs:24` |
| `ferry\trusted.json` | paired devices | JSON, no version | `rf-nearby/src/trust.rs:8` |
| `calendar*.ics` | calendar feed copies | iCalendar | `rf-app/src/dock/cal_feed.rs:156` |
| `rustyfiles.log`, `crash.log`, `shell-guard.log` | logs | text, rotated | `rf-app/src/logfile.rs`, `rf-shellguard/src/main.rs:31` |

## Local data folder

| File | Holds | Source |
|---|---|---|
| `index\` | file-name index of the drives (format not recorded) | `rf-app/src/settings.rs:1228` |
| `thumbcache\` | thumbnails | `rf-app/src/thumb_cache.rs:103` |
| `foldersizes.bin`, `network-last.txt` | caches | `rf-app/src/lib.rs:1741`, `folder_view.rs:4022` |
| `hyperdownload-history.json` | download sources | `rf-app/src/hd_history.rs:34` |
| `addons\<id>\<version>\`, `installed.json` | add-ons | `rf-app/src/addons.rs:9-11` |
| `shell-startup.log`, `shell-timing.log` | shell mode logs, each written anew; what every log holds and how long it is kept is in `runbooks/operations.md` | `rf-app/src/shell/startup.rs:20`, `rf-app/src/shell/timing.rs:14` |
| `dialog.log`, `dialog-windows-apps.txt`, `dialog\<build>\` | dialog DLL log, opt-outs, registered copy | `rf-dialog/src/lib.rs:20`, `rf-dialog/src/proto.rs:84`, `rf-app/src/lib.rs:376` |

## Elsewhere

- Extracted archive members: `%TEMP%\rustyfiles-arsiv\`, cleaned after two days
  or over a size cap (`rf-app/src/archive_view.rs:683,789`).
- Partial Ferry transfers: `<name>.ferrying` beside the destination.
- SFTP host keys: `~/.ssh/known_hosts` (`rf-win/src/sftp.rs:178`).
- macOS: settings in `UserDefaults`; `bookmarks.json`, `folder_history.json`,
  `folder_sizes.json`, `nearby/`, `addons/`, `installed.json`, `state.sock`
  under `~/Library/Application Support/rustyfiles/`.
- Linux: the XDG equivalents through `dirs`; the shared freedesktop thumbnail
  cache; edits to `mimeapps.list` and an autostart entry.
- Memory only: clipboard history (`rf-core/src/cliphist/mod.rs`), undo history
  (`rf-app/src/undo.rs`), archive and SFTP passwords.

## Rules the code follows

- **Read with `rf_core::read_config`** (retries a brief lock) and **set a broken
  file aside with `rf_core::backup_corrupt`**, which renames it to
  `<name>.bozuk-<ms>`, so the next save cannot destroy it
  (`rf-core/src/lib.rs:40,49`).
- **One bad settings value costs that value**, not the file
  (`rf-settings/src/lib.rs:3405` `parse_lenient`).
- **How settings are written** is `settings.write-rule` in
  `subsystem.settings`.

## Sharp edges (static reading, not reproduced)

- The Ferry files do not follow the set-aside rule; the consequences are in
  `crosscut.data-integrity`.
- `ReplaceFileW` without a backup name can fail with the original already gone.
  Look for the original before deleting the temporary file, as `swap_in` in
  `rf-win/src/rotate.rs` does.
- Several writers rename without syncing first (for example
  `rf-settings/src/merge.rs`, `rf-app/src/bookmarks.rs`): no cover for power
  loss.
- An older build cannot read theme appearance data with a new key:
  `subsystem.settings`, "Sharp edges".
- An older build and a newer one can share these files; only the three versioned
  stores above guard against that.

## Privacy-sensitive content

Folder history, search history and picks, tags, open tabs, download sources,
Ferry peers and logs name what the user did. `settings.toml` can hold a secret
calendar URL, unencrypted. `ferry\key.der` is a private key: mode 0600 on Unix,
only the profile's own permissions on Windows (`rf-nearby/src/identity.rs:62`).
Settings export leaves out the keys in `PRIVATE_KEYS`
(`rf-app/src/settings_transfer.rs:40`).

## Sources

`sources/normalized/local-state-files-atomic-replace.md`,
`local-state-files-serde.md`, `local-state-files-toml.md`.
