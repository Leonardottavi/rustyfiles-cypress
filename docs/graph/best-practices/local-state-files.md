# Local state files: the standard and this project's stance

Read statically on 2026-12-21; no failure below was reproduced. Which file holds what:
[data/local-state-files.md](../data/local-state-files.md).

## The standard

From [safe replacement](../sources/normalized/local-state-files-atomic-replace.md),
[serde](../sources/normalized/local-state-files-serde.md) and
[TOML](../sources/normalized/local-state-files-toml.md). Points marked (practice) are engineering
practice, not a quoted source.

1. Write a temporary file in the target's folder, then rename it over the target. `std::fs::rename` itself
   promises neither atomicity nor durability.
2. Call `sync_all` before the rename when the content must survive a power cut.
3. Give each writer its own temporary name (practice).
4. A failed read or parse never leads to saving defaults over the file (practice).
5. New fields have a serde default. Renamed fields keep an `alias`. `deny_unknown_fields` makes an older
   build reject a newer file. Unknown keys are lost on rewrite unless they are captured.
6. `ReplaceFileW` gets a backup name: without one, error 1176 can leave the original gone and only the
   replacement on disk.

## Where this project stands

| Writer | Rename | Sync | Own temp name | Broken file | Evidence |
|---|---|---|---|---|---|
| `settings.toml` | yes | no | yes | set aside; merged key by key, unknown keys kept, a mutex between processes | `crates/rf-settings/src/merge.rs:198` |
| desktop layout | yes | no | per process | set aside; a newer or unreadable file blocks saving | `crates/rf-core/src/desktop/store.rs:327` |
| tags, organizer rules | yes | no | yes | set aside | `crates/rf-core/src/tags.rs:277`, `organize/store.rs:93` |
| bookmarks (Windows) | yes | no | yes | set aside | `crates/rf-app/src/bookmarks.rs:77`, `:114` |
| dock pins | yes | yes | per process | set aside | `crates/rf-win/src/dock/ownpins.rs:461` |
| guard state | yes | no | **fixed** | set aside; a newer file is not rewritten | `crates/rf-shellguard/src/statefile.rs:103` |
| folder history | yes | no | **fixed** | not measured | `crates/rf-app/src/folder_history.rs:158` |
| download history | yes | no | **fixed** | **reads as empty** | `crates/rf-app/src/hd_history.rs:42` |
| Ferry trust list | yes | no | **fixed** | **reads as empty, then overwritten** | `crates/rf-nearby/src/trust.rs:29`, `:77` |
| Ferry identity | **no** | no | none | **either file unreadable: a new identity is written** | `crates/rf-nearby/src/identity.rs:24` |
| bookmarks (macOS) | yes (`.atomic`) | not stated | by the system | **reads as empty, then overwritten** | `macos/Sources/RustyFiles/Bookmarks.swift:76` |

**To write a new store, copy** `rf-settings/src/merge.rs` when several processes write the file, or
`rf-core/src/desktop/store.rs` when one does. Read with `rf_core::read_config`, which retries a passing
lock, and set a broken file aside with `rf_core::backup_corrupt`.

**Settings fields:** a missing key takes the default, and one bad value costs only that value
(`Settings::parse_lenient`, `crates/rf-settings/src/lib.rs:3405`).

## Departures

- **Ferry's trust list and identity** break point 4. A damaged list forgets every trusted device; a lost
  half of the identity breaks every pairing.
- **macOS bookmarks and the download history** break point 4 the same way.
- **`Appearance` denies unknown fields** (`crates/rf-settings/src/appearance.rs:10`), so an older build
  rejects a theme bundle that has a new key.
- **Most writers do not sync.** The merge comment promises safety against a crash, not a power cut.
- **Picture rotation** calls `ReplaceFileW` without a backup name, and makes up for it: after a failure it
  looks whether the original is still there before it deletes the temporary file (`crates/rf-win/src/rotate.rs`
  `swap_in`). The promise is in `crosscut.data-integrity`.

## What was not measured

Every writer in the tree: the table holds those read in this pass. Real behaviour on a power cut, on
network drives or with two processes racing. Whether each renamed field kept its alias.
