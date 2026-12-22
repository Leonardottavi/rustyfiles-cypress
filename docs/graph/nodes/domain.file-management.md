---
id: domain.file-management
tier: 2
kind: domain
title: file-management — the vocabulary of locations and operations, and which engine carries each one out
repo: crates/rf-app/src/ops.rs
owns:
  - file-management.menu
  - file-management.vocabulary
  - file-management.engine-choice
  - file-management.delete-routing
  - file-management.search-order
requires:
peers:
  - crosscut.data-integrity
  - subsystem.app-features
  - subsystem.windows-integration
  - subsystem.core-data
  - subsystem.archives
  - subsystem.cross-platform
artifacts:
  - best-practices/file-management.md
  - decisions/adr-0009-own-file-engines.md
load_when:
  - "copy, move, delete, rename, paste, flatten files"
  - "Recycle Bin, permanent delete, restore, delete confirmation"
  - "conflict, replace or skip, keep both"
  - "which engine copies, IFileOperation, fast copy, fast delete"
  - "search in a folder, name index, Everything, Windows Search"
  - "browse an archive as a folder, extract here"
  - "folder organizer rules, bulk rename, colour tags"
  - "open a phone, FTP folder, shell folder, location"
est_tokens: 1750
---

# file-management

## What this is

What a file manager's user means by "place", "copy", "delete" and "search" here, and which part of
the program does each. The promises about data are `crosscut.data-integrity`.

## What you must know

**Words.**

| Word | Meaning here |
|---|---|
| Location | anything a tab can show: a folder, drive, archive interior, shell folder (This PC, phone, Recycle Bin), FTP or SFTP place |
| Transfer | one copy or move, one Status Center card, one thread |
| Conflict | a name already taken at the destination; asked once, for all clashing files together |
| Shell engine | Windows' `IFileOperation` |
| Own engine | the project's `fastcopy`, `fastdelete` and `fastrecycle` in `crates/rf-win/src` |
| Bin | Windows' Recycle Bin; the freedesktop trash on Linux |
| Organizer rule | a condition and a target folder; run by hand or by a folder watch |

**Which engine runs** (`engine_guard.rs` `plan`, and the headers of the own engines).

| Operation | Shell window present | No shell window |
|---|---|---|
| Rename | shell engine | plain rename without replace |
| Ordinary copy or move | own engine; what it cannot do goes to the shell engine | own engine; the rest is reported |
| Paste into the same folder, links, virtual folders | shell engine | refused, nothing changed |
| Permanent delete | own engine, leftovers to the shell engine | own engine, leftovers reported |
| Delete to the bin | one rename into the bin where that is safe, else shell engine; a long path or a name ending in a dot or space never goes to the engine (`data-integrity.names-and-lengths`) | refused |
| Restore from or delete in the bin | the bin's own verbs | refused |

The one-rename path needs a fixed NTFS drive, an existing bin that is switched on, and room in it
(`fastrecycle.rs` header). A refusal is a true message, never a hang.

**Where a delete goes** (`ops.rs` `delete_paths`, `plan_delete`, `DeletePlace`). Each item goes by its own
place, never by the first one's, because search results and tags mix places:

| Place of the item | What a delete does |
|---|---|
| FTP or SFTP server | the server deletes it, for good |
| Inside an archive | leaves the archive, for good; one rewrite per archive, whatever the case of its path |
| Network share, WSL drive, or a device name (`nul`) | permanent |
| Anywhere else | the bin; permanent when the user asked for that or `delete_to_bin` is off |

The places are looked up off the interface thread, since a share or a sleeping drive can take seconds; the
question comes after, one for the whole selection, with a sentence for each thing that happens. A device
name, a server and an archive are always asked about. Otherwise `confirm_delete` decides; its "permanent
only" value also follows the bin's own confirmation setting in Windows.

**Undo** is the program's own list of inverse operations, not Explorer's.

**Search order** in a folder (`folder_view.rs:4226-4327`): own name index, then Windows Search where
the folder is indexed, then a walk. `kind:` words become extension lists.

**Archives** open as folders; opening or copying a member extracts it to a temporary folder first.
RAR files are created only through an installed WinRAR.

**Linux and macOS** have their own operation code (`crates/rf-linux/src/ops.rs`,
`macos/Sources/RustyFiles/Transfers.swift`); this table is for Windows.

## Sharp edges

- `engine_guard.rs` says writing the bin's `$I`/`$R` files by hand is unsafe without a shell, while
  `fastrecycle.rs` writes them in its guarded case. Both are intended; do not unify them.
- The engine's word that an item "will be recycled" was measured by the project as wrong for items
  larger than the bin (`fileops.rs`, issue 3806).
- Two behaviour paths exist for most operations: test a change on the own engine and on the shell
  engine.

## Where the code is

- `crates/rf-app/src/{ops,status_center,undo,conflict_dialog,archive_view}.rs`, `organizer/`
- `crates/rf-win/src/{fileops,engine_guard,fastcopy,fastdelete,fastrecycle,recycle}.rs`
- `crates/rf-win/src/{search,nameindex,indexer,wsearch,everything}.rs`
- `crates/rf-core/src/{rename,organize,recycle_bin,tags}` — pure rules

## Leaves

- `best-practices/file-management.md`: load when judging or changing extraction, naming or operation
  safety against the outside standard.
- `decisions/adr-0009-own-file-engines.md`: load when questioning why the shell engine is not used
  everywhere.

## Neighbours

- `crosscut.data-integrity`: before changing any code that writes, moves or deletes.
- `subsystem.windows-integration`: threads and the shell engine's needs.
- `subsystem.app-features`: the flow from command to card.
- `subsystem.core-data`: rename and organizer rules.
- `subsystem.archives`: archive formats, engines and extraction.
- `subsystem.cross-platform`: the other two systems.
