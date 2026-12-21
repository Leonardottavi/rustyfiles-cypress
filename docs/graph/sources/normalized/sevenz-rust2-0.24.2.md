---
source-title: sevenz-rust2 0.24.2 README, Cargo.toml, decompress.rs, CHANGELOG, advisory
source-url: https://github.com/hasenbanck/sevenz-rust2/tree/v0.24.2
source-maintainer: hasenbanck
source-version-coverage: 0.24.2 (locked, released 2026-10-30); CHANGELOG through 0.29.0
retrieved: 2026-12-21
license: Apache-2.0
raw: withheld — the fetch tool returns a model summary of the page, not the page itself
reliability: official
---

# sevenz-rust2 0.24.2

Also read: https://raw.githubusercontent.com/hasenbanck/sevenz-rust2/main/CHANGELOG.md,
https://rustsec.org/advisories/RUSTSEC-2026-0624.html,
https://rustsec.org/packages/sevenz-rust2.html.

## Pin and features
- MSRV 1.93.
- Default features: aes256, bzip2, compress, ppmd, util. Optional codecs: brotli, deflate, lz4,
  zstd.
- This repository declares `default-features = false`, `["compress", "aes256"]`. Consequences:
  - `util` is off. The crate's extraction helpers (`decompress_file` and relatives) are expected
    to be unavailable (inference from the feature list).
  - `bzip2` and `ppmd` are off, and Cargo.lock shows no `bzip2`, `ppmd-rust`, `flate2` or `zstd`
    dependency for this crate. 7z archives using BZip2, PPMd, Deflate or Zstd coders should fail
    to decode (inference; not tested).
- LZMA, LZMA2 and copy are built in; BCJ filters and Delta both directions; BCJ2 decode only.
- Solid archives: reading one entry means decoding everything before it in the block.

## Extraction helpers at 0.24.2 (`util/decompress.rs`)
- `safe_join` rejects `..`, root and drive prefix components, skips `.`, converts `\` to `/`.
- The file is made with `File::create`: overwrites, and the source showed no symlink or junction
  check.
- No size, entry-count or ratio limit.

## Not in the pin, added later (do not assume them)
| Version | Added |
|---|---|
| 0.25.0 | output bounded by declared entry size; short data rejected; CRC check fixes (last entry of a block, wrong password) |
| 0.26.0 | extraction never writes through symlinks; slow-header-parsing fixes |
| 0.27.0 | `ExtractLimits` and `decompress_*limits()` (total size, entry count, memory) |
| 0.28.0 | rejects reserved device names, colons, trailing dot/space, symlink/junction paths; bounds header counts, decoder dictionaries and nested coder sizes against the memory limit |

So at 0.24.2 a caller that drives the reader itself must bound decoded bytes, check CRC/length
behavior, sanitize Windows names, and refuse link components in the destination. Upgrading crosses
breaking changes (0.27.0 added `Error` variants); read the CHANGELOG first.

## Present in the pin
- 0.21.1: entry path validation in extraction (the advisory fix).
- 0.21.3, 0.21.4, 0.24.2: hardening against panics, infinite loops, unbounded allocations, stack
  overflow from long coder chains, quadratic open time, integer overflow.
- 0.20.1: small headers of encrypted archives are encrypted.
- 0.24.0: writer packed-stream CRC fix; `ArchiveWriter::push_raw_block`.

## Advisories
RUSTSEC-2026-0624 (CVE-2026-61725, GHSA-qh76-45cr-8xrc): extraction could write outside the
destination; patched >=0.21.1. It is the only advisory listed for the crate on 2026-12-21. The
separate, older `sevenz-rust` crate has path-traversal and unmaintained advisories
(RUSTSEC-2026-0245/0246, seen in search results only): do not substitute it.
