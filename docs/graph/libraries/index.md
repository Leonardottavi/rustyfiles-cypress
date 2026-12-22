# Libraries index

The wiki of external dependencies used by this project. Each row links
to the project-local wiki page that records the install command, used
API surface, idioms, pitfalls, and citations to upstream sources.

The index is complete against the project's manifests: every direct
dependency they declare has a row here or a row under "Deliberately
without a page". Check it by listing the manifests' direct dependencies
and comparing them with both tables; a dependency in neither is a gap.

Compared on 2026-12-21 with the workspace members and `crates/rf-mac`; versions are read from `Cargo.lock` and
`crates/rf-mac/Cargo.lock`. The two lockfiles differ, and "rf-mac" after a version marks its own. A page's own §0 is the home of
its pin. No library's import smoke test has been run (pending backfill).

| Library | Version | Page | Used by | Maintenance | License | Last reviewed |
|---|---|---|---|---|---|---|
| rust | see page | [rust](rust.md) | every crate | see page | see page | 2026-12-21 |
| swift | see page | [swift](swift.md) | macos | see page | see page | 2026-12-21 |
| filmcraft-codecs | 0.8.0 | [filmcraft](filmcraft.md) | rf-player | alpha upstream | MIT OR Apache-2.0 | 2026-12-21 |
| filmcraft-color | 0.8.0 | [filmcraft](filmcraft.md) | rf-player | alpha upstream | MIT OR Apache-2.0 | 2026-12-21 |
| filmcraft-frame | 0.8.0 | [filmcraft](filmcraft.md) | rf-player | alpha upstream | MIT OR Apache-2.0 | 2026-12-21 |
| filmcraft-media | 0.8.0 (git rev `c2f6587`) | [filmcraft](filmcraft.md) | rf-player | alpha upstream | MIT OR Apache-2.0 | 2026-12-21 |
| filmcraft-opus | 0.8.0 | [filmcraft](filmcraft.md) | rf-convert | alpha upstream | MIT OR Apache-2.0 | 2026-12-21 |
| filmcraft-time | 0.8.0 | [filmcraft](filmcraft.md) | rf-player | alpha upstream | MIT OR Apache-2.0 | 2026-12-21 |
| gpui-kit | 1.0.0 | [gpui](gpui.md) | rf-app, rf-settings | see page | see page | 2026-12-21 |
| gpui_platform_windows | 0.3.0 (`=` pin) | [gpui](gpui.md) | rf-app | see page | see page | 2026-12-21 |
| image | 0.25.10 | [image](image.md) | rf-app, rf-convert, rf-jxl (dev), rf-linux, rf-win | not recorded | MIT OR Apache-2.0 | 2026-12-21 |
| mdns-sd | 0.13.11 | [mdns-sd](mdns-sd.md) | rf-nearby | line gets no fixes | Apache-2.0 OR MIT | 2026-12-21 |
| quinn | 0.11.12 | [quinn](quinn.md) | rf-nearby | not recorded | not recorded | 2026-12-21 |
| russh | 0.66.1 | [russh](russh.md) | rf-linux, rf-win | 0.66.2 is newer | not recorded | 2026-12-21 |
| russh-sftp | 4.0.0 | [russh](russh.md) | rf-linux, rf-win | not recorded | not recorded | 2026-12-21 |
| rustls | 0.23.49; rf-mac 0.23.46 | [rustls](rustls.md) | rf-nearby | not recorded | not recorded | 2026-12-21 |
| sevenz-rust2 | 0.24.2 | [sevenz-rust2](sevenz-rust2.md) | rf-archive | 0.29.0 is newer | Apache-2.0 | 2026-12-21 |
| uniffi | 0.32.2 | [uniffi](uniffi.md) | rf-mac | see page | see page | 2026-12-21 |
| ureq | 3.5.1; rf-mac 3.5.2 | [ureq](ureq.md) | rf-app, rf-player | 3.6.0 held back | MIT OR Apache-2.0 | 2026-12-21 |
| velopack | 1.2.161 | [velopack](velopack.md) | rf-app, rf-mac | newer pre-release exists | MIT | 2026-12-21 |
| windows | 0.62.2 | [windows-rs](windows-rs.md) | 13 crates | see page | see page | 2026-12-21 |
| windows-collections | 0.3.2 | [windows-rs](windows-rs.md) | rf-glass, rf-win | see page | see page | 2026-12-21 |
| windows-core | 0.62.2 | [windows-rs](windows-rs.md) | rf-dialog, rf-glass, rf-win, rustdecoder | see page | see page | 2026-12-21 |
| windows-registry | 0.6.1 | [windows-rs](windows-rs.md) | rf-app, rf-launcher, rf-win | see page | see page | 2026-12-21 |
| zip | 9.9.0 | [zip](zip.md) | rf-archive, rf-convert, rf-linux, rf-mac (dev), rf-win | 9.10.0 is newer | MIT | 2026-12-21 |

## Deliberately without a page

Growth classed these as incidental: one narrow, conventional use each, readable at the call site, so a page would only repeat the
manifest. A row that says "candidate for a page" is the exception to revisit first. Licences are held to the list in `deny.toml` by
`cargo deny` in CI, for the root lockfile; the licence of each crate was not recorded here.

| Dependency | Version | Used by | Role | Decided |
|---|---|---|---|---|
| anyhow | 1.0.105; rf-mac 1.0.104 | 10 crates | error type | 2026-12-21 |
| blake3 | 1.8.9 | rf-nearby, rf-win | file hashes: Ferry transfers, duplicates | 2026-12-21 |
| bzip2 | 0.6.1 | rf-archive | bz2 streams in tar and single files | 2026-12-21 |
| calamine | 0.40.0 | rf-convert | spreadsheet reading | 2026-12-21 |
| cfb | 0.14.0 | rf-win | jump list containers | 2026-12-21 |
| chardetng | 0.1.17 | rf-core | text encoding guess | 2026-12-21 |
| chrono | 0.4.46 | rf-app, rf-archive, rf-core, rf-linux, rf-win | dates and times; RUSTSEC-2026-0543 (unmaintained) is accepted in `deny.toml` | 2026-12-21 |
| crc32fast | 1.5.6 | rf-archive, rf-linux, rf-win, rustdecoder (dev) | checksums | 2026-12-21 |
| crossbeam-channel | 0.5.17 | rf-app, rf-glass, rf-win | channels | 2026-12-21 |
| dirs | 6.0.0 | rf-app, rf-linux, rf-settings | user folders | 2026-12-21 |
| embed-resource | 3.0.12 | rf-app (build), rf-dialog (build), rf-elevate (build), rf-launcher (build), rf-shellguard (build) | version resources of the programs | 2026-12-21 |
| encoding_rs | 0.8.44 | rf-core, rf-linux, rf-win | text decoding | 2026-12-21 |
| env_logger | 0.11.13 | rf-app | logging of examples | 2026-12-21 |
| fast_image_resize | 6.2.0 | rf-player, rf-win | picture scaling | 2026-12-21 |
| flacenc | 0.5.1 | rf-convert | FLAC writing | 2026-12-21 |
| flate2 | 1.1.11 | rf-app (dev), rf-archive, rf-convert, rf-i18n, rustdecoder (dev) | deflate and gzip | 2026-12-21 |
| futures | 0.3.34 | rf-app | async helpers | 2026-12-21 |
| gif | 0.14.2 | rf-convert | GIF writing | 2026-12-21 |
| hadris-fs | 3.0.0-rc.4 | rf-archive | ISO and UDF images; a release candidate that parses untrusted files, candidate for a page | 2026-12-21 |
| hadris-io | 3.0.0-rc.4 | rf-archive | with `hadris-fs` | 2026-12-21 |
| hadris-iso | 3.0.0-rc.4 | rf-archive | with `hadris-fs` | 2026-12-21 |
| hadris-storage | 3.0.0-rc.4 | rf-archive | with `hadris-fs` | 2026-12-21 |
| hadris-udf | 3.0.0-rc.4 | rf-archive | with `hadris-fs` | 2026-12-21 |
| jxl-image-rs-integration | 0.8.0 | rf-jxl (dev) | reference JPEG XL decoder in tests | 2026-12-21 |
| jxl-oxide | 0.12.6 | rf-convert (dev), rf-jxl (dev) | JPEG XL decoder in tests | 2026-12-21 |
| kamadak-exif | 0.6.2 | rf-win | EXIF reading | 2026-12-21 |
| libc | 0.2.191 | rf-linux | Linux system calls | 2026-12-21 |
| lofty | 0.26.0 | rf-convert | audio tags | 2026-12-21 |
| log | 0.4.35 | 9 crates | logging facade | 2026-12-21 |
| lzma-rust2 | 0.25.0 | rf-archive | xz streams | 2026-12-21 |
| mail-parser | 1.0.4 | rf-app | e-mail preview | 2026-12-21 |
| markdown | 1.0.0 | rf-convert | Markdown in the converter (use line not confirmed) | 2026-12-21 |
| md-5 | 0.10.6 | rf-linux, rf-win | file hashes (`rf-win/src/hash.rs`, `rf-linux/src/platform.rs`) | 2026-12-21 |
| memchr | 2.8.4 | rf-app (dev), rf-core | byte search | 2026-12-21 |
| notify | 8.2.2 | rf-win | folder watching | 2026-12-21 |
| oem_cp | 2.1.2 | rf-archive | old ZIP name code pages outside Windows | 2026-12-21 |
| parking_lot | 0.12.5 | 6 crates | locks | 2026-12-21 |
| png | 0.18.1 | rf-app (dev), rf-convert, rf-linux, rf-win (dev) | PNG reading and writing | 2026-12-21 |
| proptest | 1.12.0 | rf-core (dev) | property tests | 2026-12-21 |
| psd | 0.3.5 | rf-win | Photoshop preview | 2026-12-21 |
| rarchive | 0.1.2 | rf-archive | the project's own RAR, ZIP and 7z engine, tried first when extracting; candidate for a page | 2026-12-21 |
| raw-window-handle | 0.6.2 | rf-app | native window handles | 2026-12-21 |
| rayon | 1.12.0 | 6 crates | parallel work | 2026-12-21 |
| rcgen | 0.14.12 | rf-nearby | Ferry's self-signed certificate, see [quinn](quinn.md) | 2026-12-21 |
| regex | 1.13.2 | rf-core | patterns | 2026-12-21 |
| resvg | 0.46.0 | rf-app, rf-win | SVG drawing | 2026-12-21 |
| ring | 0.17.14 | rf-nearby | SHA-256 of the Ferry certificate; crypto backend, see [rustls](rustls.md) | 2026-12-21 |
| roxmltree | 0.20.0 | rf-convert, rf-linux, rf-win | XML reading | 2026-12-21 |
| rust_xlsxwriter | 0.105.0 | rf-convert | spreadsheet writing | 2026-12-21 |
| serde | 1.0.230; rf-mac 1.0.229 | 10 crates | serialization | 2026-12-21 |
| serde_json | 1.0.157; rf-mac 1.0.154 | 9 crates | JSON; the rf-mac version is inside RUSTSEC-2026-0649 and -0650, fixed in 1.0.157 | 2026-12-21 |
| sha1 | 0.10.7 | rf-linux, rf-win | with `md-5` | 2026-12-21 |
| sha2 | 0.10.9 | rf-app, rf-linux, rf-win | download integrity, file hashes | 2026-12-21 |
| ssimulacra2 | 0.5.1 | rf-jxl (dev) | picture quality measure in tests | 2026-12-21 |
| symphonia | 0.5.5 | rf-convert | audio decoding in the converter | 2026-12-21 |
| syntect | 5.3.0 | rf-app | code colouring in previews | 2026-12-21 |
| tar | 0.4.46 | rf-archive | tar archives | 2026-12-21 |
| tempfile | 3.27.0 | rf-nearby (dev) | scratch folders in tests | 2026-12-21 |
| thiserror | 2.0.21 | rf-core, rf-mac, rf-nearby, rf-win, rustdecoder | error types | 2026-12-21 |
| tokio | 1.54.2 | rf-linux, rf-nearby, rf-win | runtime of Ferry and SFTP | 2026-12-21 |
| toml | 0.9.12+spec-1.1.0 | rf-app, rf-settings, rf-win | settings, themes, stores | 2026-12-21 |
| ttf-parser | 0.25.1 | rf-app, rf-convert | font preview; RUSTSEC-2026-0192 (unmaintained) is accepted in `deny.toml` | 2026-12-21 |
| unicode-bidi | 0.3.18 | rf-app | right-to-left text | 2026-12-21 |
| unicode-normalization | 0.1.26 | rf-core, rf-nearby | name comparison | 2026-12-21 |
| unicode-segmentation | 1.14.0 | rf-app | text segmentation | 2026-12-21 |
| webp-lossy | 0.2.0 | rf-convert | lossy WebP writing | 2026-12-21 |
| zstd | 0.14.5 | rf-app (dev), rf-archive | zstd streams | 2026-12-21 |

Outside this comparison: `fuzz/` declares `chrono` and `libfuzzer-sys` in its own workspace, and `vendor/velopack` keeps upstream's
dependencies (see [velopack](velopack.md)). `macos/Package.swift` declares no external Swift package.
