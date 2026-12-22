---
id: crosscut.data-integrity
tier: 2
kind: crosscut
title: data-integrity — what must never be lost or overwritten, in file operations and saved state
repo: crates/rf-win/src/fileops.rs
trust: true
owns:
  - data-integrity.menu
  - data-integrity.operation-invariants
  - data-integrity.names-and-lengths
  - data-integrity.state-invariants
  - data-integrity.known-gaps
requires:
  - domain.file-management
peers:
  - crosscut.trust-boundaries
  - subsystem.windows-integration
  - subsystem.archives
  - subsystem.ferry
  - subsystem.settings
  - subsystem.core-data
  - subsystem.app-features
  - expertise.local-state-files
artifacts:
  - decisions/adr-0008-settings-merge-save.md
load_when:
  - "data loss, overwrite, lost file, partial copy"
  - "copy verify, move across drives, resume a copy, journal"
  - "long path, over 260 characters, MAX_PATH, name ending in a dot or a space, trailing dot"
  - "FTP cut, FTP download, truncated download, upload collision, remote delete after a cut, upload cut off, SFTP upload"
  - "crates/rf-win/src/ftp.rs, crates/rf-win/src/remote.rs, crates/rf-win/src/desktop/shared_delete.rs, crates/rf-app/src/shell_view.rs"
  - "corrupt settings, settings lost, damaged state file, atomic write"
  - "crates/rf-win/src/fileops.rs, crates/rf-win/src/engine_guard.rs, crates/rf-win/src/fast*.rs, crates/rf-win/src/recycle*.rs"
  - "crates/rf-win/src/journal.rs, crates/rf-win/src/rotate.rs, crates/rf-win/src/organize.rs, crates/rf-win/src/vfiles.rs, crates/rf-win/src/portable.rs"
  - "crates/rf-archive/**, crates/rf-settings/**, crates/rf-linux/src/ops.rs"
  - "crates/rf-app/src/ops.rs, crates/rf-app/src/status_center.rs, crates/rf-app/src/undo.rs, crates/rf-app/src/*_rename.rs"
  - "crates/rf-app/src/archive_view.rs, crates/rf-app/src/conflict_dialog.rs, crates/rf-app/src/organizer/**, crates/rf-app/src/bookmarks.rs"
  - "crates/rf-app/src/tags.rs, crates/rf-app/src/layouts.rs, crates/rf-app/src/settings_transfer.rs"
  - "crates/rf-core/src/rename.rs, crates/rf-core/src/recycle_bin.rs, crates/rf-core/src/freedesktop_trash.rs, crates/rf-core/src/tags.rs"
  - "crates/rf-core/src/organize/**, crates/rf-core/src/desktop/store.rs, crates/rf-convert/src/lib.rs"
  - "crates/rf-nearby/src/transfer.rs, crates/rf-nearby/src/trust.rs, crates/rf-nearby/src/identity.rs"
est_tokens: 2880
---

# data-integrity

## What this is

The promises the program makes about the user's data and its own saved state, and the places where a
promise is not kept. A change under the paths in `load_when` takes the security pass.

## What you must know

**File operations.**

| Invariant | Held by |
|---|---|
| A cross-volume move deletes a source file only after its copy checks out; the default check compares size and time, not content. Exception: copies whose names differ only by a dropped end (`data.` and `data`) are compared byte by byte, since some disks keep both in one file | `crates/rf-win/src/fastcopy.rs` `check` |
| Replace copies to a temporary name and swaps at the end, so a failed or cancelled copy keeps the old file | `fastcopy.rs` |
| The copy plan is on disk before the first byte; an interrupted copy resumes and re-checks finished files | `journal.rs`, `fastcopy.rs` `interrupted`, `resume` |
| A move onto an FTP or SFTP server deletes the local items only after all chosen ones are up; skipped ones stay | `crates/rf-app/src/status_center.rs` `upload` |
| A move from a server deletes there, after the paste, only items that came down whole. An item with a part left out stays, and does not hold back the others. FTP and SFTP differ inside a folder: see "FTP" below | `crates/rf-app/src/shell_view.rs` `copy_ftp`, `crates/rf-win/src/remote.rs` `delete_fetched` |
| Two items of one upload never land on one name: the second gets a kept name ("name (2)"), as does a file against a folder | `status_center.rs` `plan_upload` |
| A move from a phone or other device deletes there only once the paste has moved every copy away | `shell_view.rs` `copy_items`, `delete_once_moved` |
| Permanent delete removes a link or junction, never its target | `fastdelete.rs` |
| A delete to the bin never becomes permanent without a question | `fileops.rs` `recycle_asking` (issue 3806), `recycle_long` for what the engine must not see |
| An operation acts on the item chosen, never on the one Windows reads its name as | `wide.rs`, see below |
| "No" to an engine question is final and is not retried | `fileops.rs` `quietly` (issue 2832) |
| A closed conflict dialog answers "none", so the copy never waits for ever | `conflict_dialog.rs` `Drop for ConflictView` |
| A picture rotation whose replace fails never deletes the only copy: the turned picture takes the original's name if that is gone, else it stays and the error says where | `crates/rf-win/src/rotate.rs` `swap_in` |
| Converters write a new file and never replace one | `crates/rf-convert/src/lib.rs:367` `write_new` |

The app answers "yes" to every engine question on a recycle (`recycle_flags`), so items the bin will
not take must be set aside before the engine sees them. `FOF_WANTNUKEWARNING` was measured by the
project and changes nothing.

**Names and lengths the shell engine gets wrong** (measured by the project, 2026-12-22).
- *Over 260 characters:* the engine announces the item as recycled, then deletes it for good and reports
  success. The same holds for a folder with such a path inside.
- *A name ending in a dot or a space*, anywhere in the path: Windows drops the end from a plain path, so
  `data.` means its sibling `data`. The engine, a plain `std::fs` call and an upload then act on the sibling.

Rules:
- `kept_from_engine` looks at every item, and inside folders, before a recycle. What it keeps back goes to the
  bin by our own rename (`fastrecycle::recycle_or_why`); what that does not take stays, and `NotRecycled`
  names a cause for each (`NotBinned`: `TooLong`, `NoRoom`, `Online`, `ReadsAsAnother`, `Os`).
- `wide::reads_as_another(path)` asks the question; `shell_name` and `misread_by_shell` refuse such a path to
  the shell. A file call that reads, writes or deletes takes the path through `wide::as_written`
  (or `verbatim`). Keep the plain path for undo, tags and display.
- The program's manifest sets `longPathAware` (`crates/rf-app/assets/rustyfiles.manifest`). It works only where
  the PC has `LongPathsEnabled`, so it replaces none of the rules above. The file is a copy of GPUI's
  manifest: see `libraries/gpui.md`.

**FTP.** Nothing unproven is deleted on the server.
- `FtpGetFileW` returns success when the server breaks a file off (426, 451). A download that a delete may follow
  reads with `FtpOpenFileW` and `InternetReadFile` and compares the bytes with the server's size, else the listed
  size. Fewer bytes is an error; no known size puts the file in `left_out`, so a cut leaves it.
- `Fetched.arrived` lists what came down whole; `ftp::delete_fetched` deletes only that. A folder that still lists
  something stays, because some servers remove a folder with all it holds.
- A listing that breaks off is an error, not a shorter list. A download never writes over an existing local item.
- `FtpPutFileW` returns success on an upload the server cut off (552, 426, a dropped connection). `ftp.rs` `upload_as`
  counts a file as up only when the last reply, if there is one, starts with 2 and the server's size (`SIZE`, else the
  listing) equals the local one. An unknown size is an error, so a move keeps the local file.
- WinINet sends names in the system's code page, where two names can become one `?.txt`. `to_server` refuses a name that
  does not survive the conversion. `sftp::local_name`, used by both protocols, refuses a name that is not valid Unicode.
- `remote::same_name` ignores case and dropped ends on FTP, so uploading `x.` over `x` asks. SFTP compares exactly.

**Elevated delete on the shared desktop.** Both helpers take a name as written, so `x.` never deletes `x`:
`shared_delete.rs` `delete_one`, and `rf-elevate` `shared_items`, which also refuses `.. ` and the like and any `:`.

**Archives and Ferry.** Extraction stays inside the destination and never overwrites unasked: the
invariants are `archives.extraction-invariants` in `subsystem.archives`. A received item is staged until
its hash matches: `subsystem.ferry`.

**Saved state.**
- One process must not undo another's settings change; the write rule is `settings.write-rule` in
  `subsystem.settings`.
- A versioned store (`organizer.json`, `desktop-layout.json`) with a newer version is never replaced
  by an empty one.
- An unreadable file is set aside before a store starts empty. The helpers, formats and locations are
  in `data/local-state-files.md`; the writers compared with the standard are in
  `best-practices/local-state-files.md`.

## Sharp edges

Names and lengths, open on 2026-12-22 (plan §12, rows 61 and 67):

- The shell engine still cannot copy a tree with long paths inside; the own engine takes long paths.
- The file clipboard (`CF_HDROP`) carries the plain path, so another program that pastes takes the sibling.
  Thumbnails and preview read the sibling too.
- On an FTP upload, `x.` and `x` inside one folder are not told apart from each other: a Windows server drops the end
  and writes both to one file. `same_name` guards only the chosen items, not what a folder holds.

Servers and devices, open on 2026-12-22 (plan §12, rows 68 to 70 and 72), from reading the code:

- SFTP: a cut deletes the folder with all it holds at paste time, files added since the download included
  (`remote::delete_fetched` calls `sftp::delete`). FTP deletes only what came down.
- FTP and SFTP: a file changed on the server between download and paste is still deleted; nothing compares it again.
- `delete_once_moved` takes temp copies that are gone as pasted, whatever removed them, and then deletes the originals.
- `ftp::download` (open one file) still uses `FtpGetFileW`, so it may give a truncated copy without an error.
- Upload, both protocols: a folder that cannot be made on the server is only logged (`upload_tree_as`, `put_tree`), because
  its files then fail. An empty folder has none, so it counts as up and a move deletes the local one (row 72).

The rest: 2026-12-21, from static reading, not reproduced.

- `crates/rf-nearby/src/trust.rs:29` reads a corrupt trust list as empty and later overwrites it;
  `identity.rs:24` makes a new identity if either key file cannot be read. Both lose all pairings.
  `crates/rf-app/src/hd_history.rs:42-56` (download history) and
  `macos/Sources/RustyFiles/Bookmarks.swift:76-90` (all Mac bookmarks) read a damaged file the same way.
- A plain copy is not verified by default (`copy_verify` is off, `rf-settings/src/lib.rs:2697`).
- Undo is in memory. Undo of a delete needs the item to be in the bin still.

## Leaves

- `decisions/adr-0008-settings-merge-save.md`: load when settings saving or a second writer is touched.

## Neighbours

- `domain.file-management`: which engine runs an operation (loaded with this node).
- `subsystem.windows-integration`: threads and the shell engine.
- `subsystem.archives`, `subsystem.ferry`, `subsystem.settings`: the engines that write what they receive
  or save.
- `subsystem.core-data`: rename and organizer rules, and the converter.
- `subsystem.app-features`: the code that starts these operations.
- `expertise.local-state-files`: the general rules for writing a state file.
- `crosscut.trust-boundaries`: hostile archives and peers.
