---
source-title: zip (zip2) 9.9.0 README, API docs and CHANGELOG
source-url: https://docs.rs/zip/9.9.0/zip/read/struct.ZipArchive.html
source-maintainer: zip-rs
source-version-coverage: 9.9.0 (locked); CHANGELOG 9.0.0 - 9.10.0
retrieved: 2026-12-21
license: MIT
raw: withheld — the fetch tool returns a model summary of the page, not the page itself
reliability: official
---

# zip 9.9.0

Also read: https://docs.rs/zip/9.9.0/zip/read/struct.ZipFile.html,
https://raw.githubusercontent.com/zip-rs/zip2/v9.9.0/README.md and
https://raw.githubusercontent.com/zip-rs/zip2/v9.9.0/CHANGELOG.md (9.10.0 and older fixes from
`master/CHANGELOG.md`). 9.9.0 is dated 2026-11-27.

## Pin and features
- MSRV 1.89 (README).
- Default features: aes-crypto, bzip2, deflate, deflate64, lzma, ppmd, time, xz, zstd. This
  repository declares `default-features = false` with `deflate-flate2-zlib-rs`, `deflate64`,
  `aes-crypto`, so bzip2, LZMA, XZ, Zstd and PPMd entries are not decodable by it.
- Deflate64, LZMA, Implode, Shrink, Reduce are read-only. Multi-disk ZIP is unsupported.
- No native async; run it on a blocking thread.

## Names: do not do
- Do not join `ZipFile::name()` onto a destination: it may be absolute or contain `..`.
- Use `enclosed_name()` (rejects NUL, escapes and absolute paths). `mangled_name()` silently
  rewrites (`foo/../bar` becomes `foo/bar`) and is the worse choice.
- The docs state no Windows reserved-name, trailing dot/space or colon (stream) checks for
  `enclosed_name`; a caller writing on Windows must not assume them.

## `ZipArchive::extract` / `extract_unwrapped_root_dir`
- Symlinks are created and followed only if the target resolves inside the destination.
- Overwrites existing files.
- Not atomic: an error can leave a partial tree.
- Does not defend against another process changing the destination during extraction.
- The docs state no limit on total size, entry count or compression ratio. The caller must bound
  them. `decompressed_size()` returns `Option<u128>` from declared values; `has_overlapping_files()`
  detects shared compressed data (the usual overlap-bomb shape).
- Since 9.0.1, reads that exceed the declared uncompressed size fail. The declared size is still
  chosen by the archive's author.

## AES
`by_index_decrypt`: the HMAC is verified only at end of the entry. Do not treat bytes as
authentic, or keep the output file, until the read finished without error.

## Advisories
https://rustsec.org/packages/zip.html (retrieved 2026-12-21). Every advisory page that was opened names a patched range that includes
9.9.0; RUSTSEC-2026-0367 was not opened.

| ID | Subject | Patched |
|---|---|---|
| RUSTSEC-2025-0168 | symlink path canonicalization, arbitrary write | >=2.3.0 |
| RUSTSEC-2026-0367 | SUID/SGID bits preserved (page not opened) | not read |
| RUSTSEC-2026-0368 | symlink targets outside destination | >=9.0.0 |
| RUSTSEC-2026-0369 | Unix permissions applied through symlinks | >=9.0.0 |
| RUSTSEC-2026-0429 | abort on huge declared symlink size | >=9.0.0 |
| RUSTSEC-2026-0545 | AES auth code unchecked on short/empty data | >=9.0.0 |
| RUSTSEC-2026-0546 | chained/absolute symlinks escape destination | >=9.0.0 |
| RUSTSEC-2026-0547 | `legacy-zip` decoders preallocate declared size | >=9.0.0 |
| RUSTSEC-2026-0548 | `ZipStreamReader` local names differ from central directory | >=9.0.5 |

RUSTSEC-2026-0548's opt-in `enforce_header_consistency(true)` is off by default: enable it when
extracting untrusted input with `ZipStreamReader`, and do not inspect with `ZipArchive` and then
extract with the stream reader without it.

## Version notes
- 9.1.2 / 9.1.3: no longer follows symlinks when creating files (including reparse-point handling).
- 9.8.1 / 9.8.2: central-directory length check and EOCD validation fixes (in this pin).
- 9.10.0 (newer than the pin) lists Unicode-comment CRC, extended-timestamp and fuzz fixes.
