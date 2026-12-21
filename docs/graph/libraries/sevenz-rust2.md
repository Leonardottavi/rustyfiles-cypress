# Library: sevenz-rust2

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 0.24 | 0.24.2 | `crates/rf-archive` | same in the `rf-mac` lockfile |

- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/hasenbanck/sevenz-rust2
- **Manifest line:** `Cargo.toml:63` (`0.24`, no default features; `compress`, `aes256`)
- **License:** Apache-2.0
- **Maintenance signal:** 0.24.2 released 2026-10-30; upstream is at 0.29.0
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

Writes and edits 7z archives. For reading it is the fallback: `own_archive` in `crates/rf-archive/src/lib.rs` tries the project's
own `rarchive` first and uses this crate only when that engine cannot extract the whole archive.

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-archive`.

## 3. Used API surface

```
Archive::read; ArchiveReader::from_archive(..).for_each_entries; BlockDecoder::new(..).for_each_entries
ArchiveWriter::{new, push_archive_entry}; ArchiveEntry; SourceReader; NtTime; Password
EncoderConfiguration, EncoderMethod, encoder_options::*; Error::{PasswordRequired, MaybeBadPassword, ..}
```

## 4. Project idioms

- Extraction drives the reader itself and shares the name, link, overwrite and `max_bytes` rules of `rf_archive` (see
  [zip](zip.md) section 4). The crate's own extraction helpers are not used.
- Entries marked as reparse points are skipped.
- Password errors are mapped in `map_7z_pw`; a header checksum error with a password given counts as a wrong password.
- Edits copy untouched blocks raw (`edit.rs`).

## 5. Pitfalls and sharp edges

- 2026-12-21, codecs: BZip2, PPMd, Deflate and Zstandard 7z archives should fail in this crate with these features (inference, not
  tested). A user sees that only if `rarchive` also declines the archive; its method list is not recorded.
- 2026-12-21, later hardening is absent: output bounded by declared size and checksum fixes (0.25.0), header and dictionary memory
  bounds (0.28.0). `rf_archive` covers names, links and total bytes when a limit is set; checksums and decoder memory are not
  covered there as far as was read.
- 2026-12-21, solid blocks: reading one entry decodes everything before it in its block.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** https://rustsec.org/packages/sevenz-rust2.html. RUSTSEC-2026-0624 is patched since 0.21.1; no other on 2026-12-21.
- Do not substitute the older `sevenz-rust` crate, which has path-traversal and unmaintained advisories.
- **Watcher:** `cargo deny` in CI on pull requests.

## 8. Upgrade path

- **Next pin watched:** 0.28.0 or later, for the bounds above. The way there has breaking changes (0.27.0 added `Error` variants);
  read the changelog first.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/sevenz-rust2-0.24.2.md](../sources/normalized/sevenz-rust2-0.24.2.md): https://github.com/hasenbanck/sevenz-rust2/tree/v0.24.2, retrieved 2026-12-21

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
