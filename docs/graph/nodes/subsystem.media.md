---
id: subsystem.media
tier: 2
kind: subsystem
title: media — video and audio playback, the GPU decoder, JPEG XL encoding and the fuzz targets
repo: crates/rustdecoder
owns:
  - media.playback-routes
  - media.crate-map
  - media.thumbnail-helper
  - media.fuzz-reach
requires:
peers:
  - expertise.filmcraft
  - expertise.windows-rs
  - expertise.windows-platform
  - subsystem.app-features
  - subsystem.core-data
  - crosscut.trust-boundaries
libraries:
  - filmcraft
  - ureq
load_when:
  - "editing crates/rf-player/**, crates/rustdecoder/**, crates/rf-jxl/**, tools/gpustress/**, fuzz/**"
  - "rf-player, rustdecoder, rf-jxl, gpustress, fuzz target, cargo fuzz"
  - "video playback, video preview, video thumbnail, seek, audio sync, hardware decoding"
  - "H.264, HEVC, VP9, AV1, ProRes, container, MP4, MKV, demux, codec, Direct3D 11, DXVA"
  - "JPEG XL encoder, jxl"
est_tokens: 770
---

# media

## What this is

`rf-player` plays media for previews with FilmCraft's software decoders.
`rustdecoder` is the project's own container parser and GPU video engine.
`rf-jxl` is a JPEG XL encoder without dependencies. `tools/gpustress` is a
developer load generator, and `fuzz/` a separate workspace of fuzz targets.

## What you must know

**Playback route in DirectLook** (`crates/rf-app/src/look/viewers/video.rs:95-180`):

1. Default: `rf-player` with FilmCraft, on the CPU, in process.
2. Media Foundation hardware decoding when the pixel rate is above the
   software limit (`:221`) or when `rf-player` cannot open the file.
3. `rustdecoder` only with `RUSTYFILES_RUSTDECODER=1` (`rd_video.rs:37`).

**Video thumbnails** use `rustdecoder` by default, in a helper process
(`rustyfiles.exe --thumb-helper`), and fall back to the shell's thumbnail
(`crates/rf-app/src/video_thumb.rs:7-30`). The helper exists because release
builds abort on panic: a hostile file ends the helper, not the app. Pool
limits are at `video_thumb.rs:39-57`; the wire format is in
`api/local-ipc.md`.

- Every container reader fills one flat sample table (`rustdecoder/src/mp4.rs`)
  and `container::read` picks the reader from the first bytes
  (`container.rs:16-36`). Parser size caps: `mp4.rs:21`, `mkv.rs:30`,
  `mxf.rs:41`.
- Closing a preview must stop reads of the file (issue 2301): use
  `open_abortable` (`rf-player/src/source.rs:66-108`).
- `rf-jxl` promises the same bytes for any thread count
  (`rf-jxl/src/lib.rs`). Its only product caller found is
  `crates/rf-convert/src/lib.rs:314`.
- HDR tone mapping exists in `rustdecoder` (`present.rs`) and not in
  `rf_player::to_bgra`.

**What fuzzing reaches.** The five targets (`archive`, `jpeg_dc`,
`media_duration`, `ical`, `textload`) call only `rf-archive` and `rf-core`. No
target reaches `rustdecoder`, FilmCraft or `rf-jxl`.

## Sharp edges

From static reading on 2026-12-21, not reproduced:

- FilmCraft decodes untrusted files in the DirectLook process, and
  `rd_video::probe` also parses there. `catch_unwind` cannot help while release
  builds abort on panic.
- `rf-player/src/png.rs:78-80` sizes a buffer from the PNG header without a cap.
- Tests that need `ffmpeg` or a GPU return early and count as passed
  (`rustdecoder/tests/container_robust.rs:45`): a green run may assert nothing.
  Whether the CI runners have either is not recorded.
- Damaged-file tests cover TS, M2TS, AVI and VOB, not MP4, MKV or MXF in that
  file; other test files were not inspected.
- Three extension lists can drift: `container::EXTENSIONS`, the literal list at
  `rd_video.rs:47`, and FilmCraft's own.
- Several tests, the `archive` fuzz target and `tools/hybrid-bench.ps1` write to
  the system temp folder, which the kernel forbids to agents.
- `rustdecoder/src/mkv.rs` is seen as binary by search tools: search with `-a`.

## Where the code is

`crates/rf-player`, `crates/rustdecoder`, `crates/rf-jxl`, `tools/gpustress`,
`fuzz/fuzz_targets`. The design note is `docs/design/rustdecoder.md`; it says
rustdecoder replaces FilmCraft, which is not the default today.

## Neighbours

- `expertise.filmcraft`: when the decoder API or its pinned revision is in play.
- `expertise.windows-rs`, `expertise.windows-platform`: for Direct3D, WASAPI and COM calls.
- `subsystem.app-features`: owns the DirectLook viewers and the thumbnail pool.
- `subsystem.core-data`: owns the parsers the fuzz targets do reach.
- `crosscut.trust-boundaries`: when a parser of untrusted media changes.
