---
source-title: FilmCraft README, workspace manifest, media and codecs crate docs, security page
source-url: https://github.com/storytold/filmcraft/tree/c2f65871e998cca4700a74dbcf9348cab51fb06b
source-maintainer: ArtCraft Team and FilmCraft contributors (storytold)
source-version-coverage: git rev c2f65871e998cca4700a74dbcf9348cab51fb06b, workspace version 0.8.0
retrieved: 2026-12-21
license: MIT OR Apache-2.0
raw: withheld — the fetch tool returns a model summary of the page, not the page itself
reliability: official
---

# FilmCraft at rev c2f6587

Files read at the rev: `README.md`, `Cargo.toml`, `crates/media/src/lib.rs`,
`crates/codecs/src/lib.rs`. https://github.com/storytold/filmcraft/security is not
revision-pinned. `SECURITY.md` returned 404 at the rev.

## What it is
A pure-Rust non-linear video editor whose codec and container crates are usable as libraries.
It calls itself alpha and fast-moving; no API stability promise was seen. Pin by rev.

## Build facts
- Edition 2024, `rust-version` 1.95.
- Workspace lint `unsafe_code = "forbid"` (covers its own crates, not their dependencies).
- Upstream's dev profile raises `opt-level` to 3 for the decoder crates; those profile settings do
  not carry over to a consumer's workspace.
- README names symphonia (MPL-2.0) for MP3, FLAC, ALAC, Vorbis. Licence review should include it.

## Coverage
- Video decode: H.264, HEVC, VP8, VP9, AV1, APV, ProRes, DNxHD/HR, MJPEG, MPEG-2.
- Audio decode: AAC-LC, Opus, MP3, FLAC, ALAC, Vorbis, PCM, and more in MPEG streams.
- Containers: MP4/MOV, Matroska/WebM, MXF, Ogg, MPEG TS/PS, AVI, Y4M, audio files.

## `filmcraft-media`
- `MediaSource` (`Send + Sync`): `info()`, `video_frame()`, `audio()`, `audio_stream()`.
  `SharedSource = Arc<dyn MediaSource>`.
- Times are media time in ticks. A source may return a larger frame than the requested scale.
- `MediaError`: Unsupported, Io, Decode, NoStream, Offline, Cancelled.
- `open_path` reads the whole file into memory. Use a `ByteReader`-based opener for large files.
- Audio stream count from the file is capped (`MAX_AUDIO_STREAMS` = 64).

## `filmcraft-codecs`
- `openers()` returns in-memory openers; `reader_openers()` returns `ByteReader` openers that index
  first and load samples on demand.
- Decoder registry: `register_video_decoder` factories are tried before the software decoders
  (hardware decoder seam); `software_video_decoder` is the fallback when hardware fails.
- `CodecError`: Unsupported, Decode, Container, Cancelled.
- GOP random access decodes forward from the preceding sync sample and caches the GOP's frames;
  `cached_bytes()` / `gop_stats()` report it. The crate docs state no cache size limit
  (`FRAME_BUDGET` is exported, its meaning was not read).

## Untrusted input
- Both crates deny `unwrap`, `expect`, `panic!`, `unimplemented!`, `todo!`, `unreachable!` outside
  tests by clippy lint. That is not a no-panic guarantee: indexing, arithmetic and allocation
  failures are outside those lints.
- The README and both crate docs state no fuzzing, memory or time limit for hostile files. Do not
  assume any.

## Security and advisories
No published advisories on the repository page. The policy welcomes reports about inputs;
private vulnerability reporting is not enabled there. RustSec was not searched for the git crates
(they are not crates.io releases here).

## Not retrieved
`frame`, `color`, `time`, `opus` crate docs, and decoder internals.
