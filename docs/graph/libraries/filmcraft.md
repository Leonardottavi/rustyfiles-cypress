# Library: filmcraft

## 0. Pin

| Major | Exact version | Projects / paths | Notes |
|---|---|---|---|
| 0.8 | 0.8.0, git rev `c2f65871e998cca4700a74dbcf9348cab51fb06b` | `crates/rf-player` (`media`, `codecs`, `frame`, `color`, `time`), `crates/rf-convert` (`opus`) | pinned by rev |

- **Ecosystem:** Cargo, git
- **Registry / source:** https://github.com/storytold/filmcraft
- **Manifest line:** `Cargo.toml:27-32`; allowed in `deny.toml` `[sources]`
- **License:** MIT OR Apache-2.0; it uses symphonia (MPL-2.0)
- **Maintenance signal:** upstream calls itself alpha and fast-moving
- **Last reviewed:** 2026-12-21 by docs-librarian (growth)
- **Smoke test:** no import smoke test was run (pending backfill).

## 1. Role in this project

The preview player's software decoders and containers (`crates/rf-player`), the default route for video and audio preview, and the
Opus decoder of the converter (`crates/rf-convert/src/audio.rs`). It decodes untrusted files inside the app process.

## 2. Install

A Cargo dependency, no separate install. Discovered, not executed: `cargo build --locked -p rf-player`.

## 3. Used API surface

```
filmcraft_media::{FrameRequest, MediaInfo, SharedSource, ByteReader, VIDEO_EXTENSIONS, AUDIO_EXTENSIONS}
filmcraft_media::reader::{FileReader, open_reader_within}   # source.rs, stream.rs
filmcraft_codecs::{reader_openers, openers, register_video_decoder, VideoDecoder, DecodedFrame, CodecError}
filmcraft_frame::PixelData; filmcraft_color::ColorInfo; filmcraft_time::Tick
filmcraft_opus::Decoder   # rf-convert audio.rs
```

## 4. Project idioms

- Open through `open_reader_within` with a `ByteReader`. The whole-file openers are allowed only up to `WHOLE_FILE_MAX` (64 MiB).
- `Abortable` makes every read fail once a preview is closed (issue 2301: a 75 GB file on a NAS was still being read).
- Frame times from FilmCraft are mostly 0; `Media::frame_at` computes the time from the frame rate.
- QuickTime PNG video is an extra decoder registered once (`png.rs` `register`), called before a file is opened.

## 5. Pitfalls and sharp edges

- 2026-12-21, hostile files: upstream states no fuzzing, memory or time limit. Its no-panic lints do not cover indexing, arithmetic
  or allocation, and the release profile aborts on panic.
- 2026-12-21, not fuzzed here: no nightly target reaches FilmCraft (`fuzz/fuzz_targets`).
- 2026-12-21, uncapped buffer: `crates/rf-player/src/png.rs` `decode` sizes a buffer from the PNG header with no cap (static reading,
  not reproduced).
- 2026-12-21, extension lists: `can_open` uses FilmCraft's lists, which can drift from the lists in `rustdecoder` and `rd_video.rs`.
- 2026-12-21, GOP cache: upstream documents no size limit.

## 6. Deprecations in this version

Deprecations are not recorded.

## 7. Security

- **Advisory feed:** the repository's security page; none published on 2026-12-21. RustSec was not searched for the git crates, so
  `cargo deny` cannot be relied on for them.
- **Watcher:** none recorded.

## 8. Upgrade path

Move all six `rev` values together. No API stability is promised, so expect source changes in `source.rs`, `stream.rs` and `png.rs`.

## 9. Performance & cost notes

Performance and cost are not recorded.

## 10. References

Upstream statements on this page come from the sources below; statements about this project cite their path and were
read statically.

- [normalized/filmcraft-c2f6587.md](../sources/normalized/filmcraft-c2f6587.md): https://github.com/storytold/filmcraft/tree/c2f65871e998cca4700a74dbcf9348cab51fb06b, retrieved 2026-12-21

Retrieval records: [sources/index.md](../sources/index.md).

## 11. Alternatives considered

`crates/rustdecoder` is the project's own decoder, used by default for video thumbnails; `docs/design/rustdecoder.md` says it is to replace FilmCraft.

## 12. Changelog

- 2026-12-21: created at growth from the evidence ledgers and the normalized sources.
