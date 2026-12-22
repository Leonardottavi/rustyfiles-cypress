# Library: image

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 0.25 | 0.25.10 | `crates/rf-app`, `rf-win`, `rf-linux`, `rf-convert`; dev in `rf-jxl` | each crate names its own formats |

- **Ecosystem:** Cargo
- **Registry / source:** https://github.com/image-rs/image
- **Manifest line:** `Cargo.toml:46` (`0.25`, no default features)
- **License:** MIT OR Apache-2.0
- **Maintenance signal:** not recorded
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

Decodes and encodes pictures: previews and thumbnails (`crates/rf-win/src/look/decode.rs`), icons, screenshots, theme assets, and
the converter (`crates/rf-convert/src/lib.rs`). Most inputs are untrusted files.

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-convert`.

## 3. Used API surface

```
ImageReader::{new, with_format, open}.with_guessed_format().limits(..), into_dimensions, into_decoder, decode
Limits; load_from_memory[_with_format]; DynamicImage::{from_decoder, apply_orientation}
codecs::{gif, png, webp}::*Decoder + AnimationDecoder + ImageDecoder::set_limits
codecs::{png, jpeg, webp, bmp, tiff, gif, qoi}::*Encoder; imageops::resize
```

## 4. Project idioms

- `decode_limits()` in `look/decode.rs` is passed to decoders built directly, because they start with no limits. Animations also stop
  at `MAX_FRAMES` (4096) and `MAX_FRAME_BYTES` (768 MiB).
- Where a size matters, read dimensions first and refuse, then decode: `crates/rf-win/src/design.rs` `decode`,
  `crates/rf-app/src/theme_bundle.rs`.
- Pictures from the web are refused beyond 8192 px a side (`addons_page.rs` `decode_shot`).
- Formats are per-crate features. Cargo unifies them, so a workspace build can decode more than one crate names.

## 5. Pitfalls and sharp edges

- 2026-12-21, panics: upstream lists "many decoders will panic on malicious input" as a known issue. Under the release profile's
  `panic = "abort"`, `catch_unwind` cannot save the process.
- 2026-12-21, direct decoders without limits: `crates/rf-app/src/dock/start_button.rs` `decode_raster_custom_icon` builds GIF, WebP
  and PNG decoders with no `set_limits`; only the frame count is capped. The file is one the user picks (static reading, not
  reproduced).
- 2026-12-21, best effort: `max_alloc` (512 MiB by default) may be ignored by some decoders; width and height limits are strict.
- 2026-12-21, AVIF: the `avif` feature only encodes. Decoding needs `avif-native`, which is not enabled.
- 2026-12-21, orientation: `decode()` does not apply EXIF orientation; `look/decode.rs` does it itself.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** https://rustsec.org/packages/image.html. Only two old entries, neither for this line, on 2026-12-21. The codec
  crates underneath (`png`, `tiff`, `zune-jpeg`, `gif`, `exr`) were not checked.
- **Watcher:** `cargo deny` in CI on pull requests.

## 8. Upgrade path

Not recorded for this pin.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/image-0.25.10.md](../sources/normalized/image-0.25.10.md): https://github.com/image-rs/image, retrieved 2026-12-21

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

Alternatives are not recorded.

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
