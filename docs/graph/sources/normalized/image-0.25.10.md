---
source-title: image crate 0.25.10, release notes, limits and reader source
source-url: https://github.com/image-rs/image
source-maintainer: The image-rs Developers
source-version-coverage: 0.25.10 (locked); release notes back to 0.25.7
retrieved: 2026-12-21
license: MIT OR Apache-2.0
raw: raw/image-2026-12-21.md (CHANGES.md) and raw/image-2026-12-21.txt (src/io/limits.rs), copied from the locally vendored 0.25.10 crate source
reliability: official
---

# image 0.25.10

## Pin and build
- MSRV 1.88.0, edition 2021.
- Default features are `rayon` plus `default-formats`. A consumer with `default-features = false`
  gets only the formats it names.
- `avif` pulls the `ravif` encoder. AVIF decoding is a separate feature, `avif-native`
  (`mp4parse` + `dav1d`). Enabling `avif` alone does not decode AVIF.
- `ico` implies `bmp` and `png`.

## Upstream's stated known issue
CHANGES.md lists under "Known issues" that many decoders will panic on malicious input, and that
pixel color space is not clearly communicated. Treat decoding of untrusted files as a path that
can panic. Under `panic = "abort"` a panic cannot be caught.

## Resource limits (`image::Limits`)
- Default: `max_alloc` = 512 MiB, no width or height limit.
- `max_image_width` / `max_image_height` are strict. `max_alloc` is best-effort: some decoders
  may ignore it. The output buffer counts toward it.
- `Limits::no_limits()` / `ImageReader::no_limits()` removes all of them.
- `ImageReader::new` / `with_format` start with the default limits; `limits(..)` replaces them.
- `decode()` reserves `total_bytes()` against `max_alloc` before allocating the image.
- `into_decoder()` passes limits via `set_limits`; it does not reserve the output buffer.
- The `ImageDecoder::set_limits` trait default checks only dimensions. Building a codec decoder
  directly applies no limits until `set_limits` is called.
- Only the PNG decoder receives limits at construction; other formats get them afterwards, so
  header parsing happens before the limits are set.
- The limits bound one decode. They say nothing about frame counts over time in animations or
  about many concurrent decodes (inference from the API, not an upstream statement).

## Format detection and orientation
- `with_guessed_format()` sniffs up to 16 bytes; if it cannot tell, the previous format (from the
  path extension) stays.
- Registered decoding hooks take part in guessing; hook extensions are lowercased since 0.25.10.
- EXIF orientation is exposed by `ImageDecoder::orientation()`; apply it with
  `DynamicImage::apply_orientation`. `decode()` as read here does not call either.

## Changes that matter at this pin
- 0.25.10: TGA panic fix (palette indices), `tiff` 0.11, `ravif` 0.13, `load_from_memory` honors
  detection hooks, MSRV raised to 1.88.
- 0.25.9: XMP/IPTC/ICC readers, EXR uses threads only with `rayon`, empty JPEG and TGA rejected.
- 0.25.8 re-released the yanked 0.25.7 and reverted a `load_from_memory` signature change.

## Advisories
https://rustsec.org/packages/image.html (retrieved 2026-12-21) lists RUSTSEC-2020-0073 and
RUSTSEC-2019-0014 only, both older than this line. Advisories of codec crates underneath
(`png`, `tiff`, `zune-jpeg`, `gif`, `exr`, ...) were not checked.
