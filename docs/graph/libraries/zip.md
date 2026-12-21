# Library: zip

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 9 | 9.9.0 | `crates/rf-archive`, `rf-convert`, `rf-win`, `rf-linux`, `vendor/velopack`; dev in `rf-mac` | one version across both lockfiles |

- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/zip-rs/zip2
- **Manifest line:** `Cargo.toml:62` (`9.3`, no default features; `deflate-flate2-zlib-rs`, `deflate64`, `aes-crypto`)
- **License:** MIT
- **Maintenance signal:** 9.9.0 released 2026-11-27; 9.10.0 is newer
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

Writes ZIP archives, edits them, and reads the ones the project's own engine `rarchive` cannot fully handle
(`crates/rf-archive/src/lib.rs` `own_zip`). It also reads and writes ZIP-based documents (`rf-convert`, `rf-win/src/docs`) and app
packages (`rf-win/src/apppkg.rs`).

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-archive`.

## 3. Used API surface

```
ZipArchive::{new, by_index, by_index_raw, by_name, file_names}; read::ZipFile::{name, name_raw, encrypted, is_symlink, size}
ZipWriter::{new, start_file, merge_archive}; write::SimpleFileOptions.with_aes_encryption(AesMode::Aes256, ..)
CompressionMethod::{Stored, Deflated}; DateTime; result::ZipError
```

## 4. Project idioms

- The crate's `extract()` is not used. Extraction goes through `rf_archive`, which checks every name first (`sanitize`), skips
  links, never follows a link inside the destination (`unlinked`) and never overwrites unless told to.
- `Options::max_bytes` bounds what is written, by real bytes. `None` means no limit: set it for any copy the user did not ask for.
- Names without the UTF-8 flag go through `names::entry_name` (the user's OEM code page).
- Readers of single members cap them: `MAX_MEMBER` (8 MiB) in `apppkg.rs`, 64 MiB in `docs/mod.rs`, `MAX_ENTRY` (256 MiB) in
  `doc_read.rs`.

## 5. Pitfalls and sharp edges

- 2026-12-21, names: never join `ZipFile::name()` to a folder. In version 9 `name()` returns a `Result`.
- 2026-12-21, missing codecs: bzip2, LZMA, XZ, Zstandard and PPMd entries are not decodable by this feature set. Whether `rarchive`
  covers them is not recorded.
- 2026-12-21, AES: the authentication code is checked only at the end of an entry; do not keep output of a failed read.
- 2026-12-21, limits: a user's extraction, and the add-on install (`addons.rs`, `rf_archive::extract`), run with no byte limit.
- 2026-12-21, silent cut: `doc_read.rs` `zip_read` truncates at its cap instead of reporting an error.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** https://rustsec.org/packages/zip.html. Every page opened on 2026-12-21 names a patched range that includes 9.9.0;
  RUSTSEC-2026-0367 was not opened.
- Keep the version at 9.0.5 or later (RUSTSEC-2026-0548).
- **Watcher:** `cargo deny` in CI on pull requests.

## 8. Upgrade path

- **Previous:** `vendor/velopack` moved from 8.6 to 9 on 2026-12-19, so the tree has one `zip` (`VENDORED.md`).
- **Next:** 9.10.0 lists Unicode-comment, timestamp and fuzz fixes.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/zip-9.9.0.md](../sources/normalized/zip-9.9.0.md): https://docs.rs/zip/9.9.0/zip/read/struct.ZipArchive.html, retrieved 2026-12-21
- [normalized/file-management-extraction.md](../sources/normalized/file-management-extraction.md): https://cwe.mitre.org/data/definitions/22.html, retrieved 2026-12-21

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
