---
source-title: std::fs rename and File docs; Win32 MoveFileExW, ReplaceFileW, FlushFileBuffers; POSIX rename; tempfile NamedTempFile; Foundation atomic write
source-url: https://doc.rust-lang.org/1.99.0/std/fs/fn.rename.html ; https://doc.rust-lang.org/1.99.0/std/fs/struct.File.html ; https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw ; https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew ; https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers ; https://pubs.opengroup.org/onlinepubs/9799919799/functions/rename.html ; https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html ; https://developer.apple.com/documentation/foundation/nsdata/writingoptions/atomic
source-maintainer: Rust Project; Microsoft; The Open Group; tempfile; Apple
source-version-coverage: "Rust std 1.99.0; POSIX 2024; tempfile 3.27.0; Win32 pages dated 2025-07-01"
retrieved: 2026-12-21
license: see source
raw: withheld — WebFetch output only; no page file held and no download made
reliability: official
---

# Replacing a state file safely

## Rename
- `std::fs::rename` replaces an existing target and fails across filesystems. Windows: uses
  `MoveFileExW`, falling back to `SetFileInformationByHandle`; POSIX-like semantics need Windows 10
  1607+ and filesystem support, otherwise the target must not be a directory. The std page makes
  **no atomicity or durability promise** and says behaviour may change.
- POSIX `rename` is atomic to other threads: the name refers to the old or the new file. It gives no
  durability guarantee.
- The `MoveFileExW` page read states no atomicity. `MOVEFILE_COPY_ALLOWED` turns a cross-volume
  move into copy plus delete. `MOVEFILE_WRITE_THROUGH` waits until the move is on disk.
- `ReplaceFileW` keeps the old file's creation time, DACLs, attributes, streams; all files on one
  volume. Failure 1176 without a backup name can leave the target **gone** with the replacement
  still under its own name; 1177 leaves the old file under another name. Pass a backup name and
  handle both. `REPLACEFILE_WRITE_THROUGH` is not supported.

## Durability
- Closing a `File` by drop ignores errors. Call `sync_all()` before the rename if the new content
  must survive power loss (`sync_data` may skip metadata). The Win32 flush call,
  `FlushFileBuffers`, needs a handle with write access; that std uses it on Windows is inference.
- `tempfile` `persist` replaces atomically per its docs, but syncs neither file nor directory.
  `persist_noclobber` is not guaranteed atomic everywhere.
- Swift: `Data.write(options: .atomic)` writes an auxiliary file then replaces the original. No
  power-loss guarantee stated.

## Locking (stable since Rust 1.89)
`File::lock`/`try_lock`: may be advisory or mandatory depending on platform; fails on Windows for an
append-only handle; locking twice on one handle is unspecified. Lock a separate lock file, not the
file being renamed over (inference).

## Pitfalls for this tree (static grep, not a review)
- Practice differs by writer. `sync_all`/`sync_data` appear in `rf-win/src/dock/` (ownpins,
  recents, startpins, tray_order), `rf-win/src/journal.rs` and `rf-linux/src/ops.rs`; other
  writers seen (for example `rf-settings/src/merge.rs`, `rf-app/src/bookmarks.rs`) rename without
  a sync, which does not cover power loss.
- `rf-win/src/rotate.rs:140` calls `ReplaceFileW` with no backup name and deletes the temporary on
  any error. By the Microsoft page, error 1176 in that case leaves the original gone and the
  replacement under its own name, so the delete would remove the only copy. Read from code and
  docs, not reproduced.
- A fixed temporary name is shared by concurrent writers or instances; use a unique name in the
  target's directory (inference).
- A failed read or parse must not be followed by saving defaults over the file (practice, not from
  these pages).
