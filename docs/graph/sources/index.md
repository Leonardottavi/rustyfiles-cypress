# Sources index

Every external source ingested by this project. Raw snapshots in
`raw/` (when license allows — and when it does not, the normalized
file's `raw:` line says so); normalized clean-markdown summaries in
`normalized/`.

| Source | URL | Maintainer | Retrieved | Version | Reliability | Relevance | Notes |
|---|---|---|---|---|---|---|---|
| Velopack client docs, releases, vendored source | https://github.com/velopack/velopack.docs/tree/master/docs | Velopack | 2026-12-21 | library 1.2.161; docs unversioned | official | update client, hooks, install layout | normalized/velopack-client-1.2.161.md |
| Velopack packaging, signing, CI docs | https://docs.velopack.io/ | Velopack | 2026-12-21 | docs master 2026-12-21 (vpk pinned 1.2.161) | official | release workflow | normalized/velopack-packaging-ci.md |
| ureq README, source, CHANGELOG | https://github.com/algesten/ureq/tree/3.5.1 | algesten | 2026-12-21 | 3.5.1 | official | HTTP client, proxy, TLS, limits | normalized/ureq-3.5.md |
| GitHub Actions secure use | https://docs.github.com/en/actions/reference/security/secure-use | GitHub | 2026-12-21 | docs main 2026-12-21; checkout README v4 | official | workflow hardening | normalized/github-actions-security.md |
| GitHub releases, caches, environments, attestations | https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases | GitHub | 2026-12-21 | docs main 2026-12-21 | official | release pipeline | normalized/github-actions-release.md |
| SignPath GitHub integration and Foundation terms | https://docs.signpath.io/trusted-build-systems/github | SignPath | 2026-12-21 | action v3.2; docs and terms 2026-12-21 | official | code signing | normalized/signpath-github-actions.md; no raw (licence) |
| Regulation (EU) 2016/679 (GDPR) | https://eur-lex.europa.eu/eli/reg/2016/679/oj | Publications Office of the EU | 2026-12-21 | original OJ L 119 text, CELEX 32016R0679 | official | data sent from the user's device | normalized/user-data-transmission-gdpr.md; corrigenda not retrieved |
| FilmCraft README, manifest, media/codecs crate docs | https://github.com/storytold/filmcraft/tree/c2f65871e998cca4700a74dbcf9348cab51fb06b | storytold | 2026-12-21 | rev c2f6587 (0.8.0) | official | media decoding | normalized/filmcraft-c2f6587.md; alpha, no stated hostile-input limits |
| image release notes, limits and reader source | https://github.com/image-rs/image | image-rs | 2026-12-21 | 0.25.10 | official | image decoding | normalized/image-0.25.10.md; decoders may panic on malicious input |
| zip README, API docs, CHANGELOG, RustSec | https://docs.rs/zip/9.9.0/zip/read/struct.ZipArchive.html | zip-rs | 2026-12-21 | 9.9.0 | official | ZIP read/write | normalized/zip-9.9.0.md; no size limits in extract |
| sevenz-rust2 README, source, CHANGELOG, RustSec | https://github.com/hasenbanck/sevenz-rust2/tree/v0.24.2 | hasenbanck | 2026-12-21 | 0.24.2 | official | 7z read/write | normalized/sevenz-rust2-0.24.2.md; later hardening absent at pin |
| CWE-22, CWE-409, OWASP upload, zip bomb paper, Python pitfalls | https://cwe.mitre.org/data/definitions/22.html | MITRE, OWASP, USENIX, PSF | 2026-12-21 | CWE 5.1; WOOT 2019 | official | safe extraction | normalized/file-management-extraction.md |
| Win32 naming files and paths | https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file | Microsoft | 2026-12-21 | updated 2025-04-11 | official | name sanitizing | normalized/file-management-windows-names.md |
| Rust Edition Guide, 2024 | https://doc.rust-lang.org/edition-guide/rust-2024/index.html | Rust Project | 2026-12-21 | edition 2024 | official | rust | normalized/rust-edition-2024.md |
| std unsafe, Book 9.3, API Guidelines | https://doc.rust-lang.org/std/keyword.unsafe.html | Rust Project | 2026-12-21 | stable as served | official | rust | normalized/rust-errors-unsafe-api.md |
| Book 11.3, cargo test | https://doc.rust-lang.org/cargo/commands/cargo-test.html | Rust Project | 2026-12-21 | stable as served | official | rust | normalized/rust-testing.md |
| Swift API Design Guidelines | https://www.swift.org/documentation/api-design-guidelines/ | Swift project | 2026-12-21 | unversioned, as served | official | swift | normalized/swift-api-design.md |
| Swift concurrency and testing | https://github.com/swiftlang/swift-migration-guide | swiftlang | 2026-12-21 | Swift 6 toolchain, main branches | official | swift | normalized/swift-concurrency-testing.md; package builds in Swift 5 mode |
| TOML spec and toml crate | https://toml.io/en/v1.1.0 | TOML project, toml-rs | 2026-12-21 | TOML 1.0.0/1.1.0, toml 0.9.12+spec-1.1.0 | official | local-state-files | normalized/local-state-files-toml.md |
| serde, serde_json, RustSec | https://serde.rs/container-attrs.html | serde-rs, RustSec | 2026-12-21 | serde 1.0.230, serde_json 1.0.157 | official | local-state-files | normalized/local-state-files-serde.md; rf-mac lock has 1.0.154 (RUSTSEC-2026-0649/0650) |
| Atomic file replacement | https://doc.rust-lang.org/1.99.0/std/fs/fn.rename.html | Rust Project, Microsoft, Open Group | 2026-12-21 | std 1.99.0, POSIX 2024, tempfile 3.27.0 | official | local-state-files | normalized/local-state-files-atomic-replace.md |
| quinn API, releases, advisories | https://docs.rs/quinn/0.11.12/quinn/ | quinn-rs | 2026-12-21 | 0.11.12 (proto 0.11.19, udp 0.5.16) | official | QUIC transport (rf-nearby) | normalized/quinn-0.11.md; no open advisory found |
| rustls API, advisories | https://docs.rs/rustls/0.23.49/rustls/ | rustls | 2026-12-21 | 0.23.49 (webpki 0.103.17) | official | TLS and custom verifiers (rf-nearby) | normalized/rustls-0.23.md; no open advisory found |
| mdns-sd docs, source, changelog, issues | https://docs.rs/mdns-sd/0.13.11/mdns_sd/ | keepsimple1 | 2026-12-21 | 0.13.11 | official | LAN discovery (rf-nearby) | normalized/mdns-sd-0.13.md; LAN-reachable panics unfixed in 0.13, no advisory filed |
| russh docs, releases, advisories | https://docs.rs/russh/0.66.1/russh/ | Eugeny | 2026-12-21 | 0.66.1 | official | SSH client (rf-win, rf-linux) | normalized/russh-0.66.md; no open advisory found |
| russh-sftp client docs | https://docs.rs/russh-sftp/4.0.0/russh_sftp/client/ | AspectUnk | 2026-12-21 | 4.0.0 | official | SFTP client (rf-win, rf-linux) | normalized/russh-sftp-4.0.md; no published advisories |
| GPUI guides and API docs | https://gpui.rs/docs/ | Zed Industries | 2026-12-21 | gpui 0.3.0 | official | UI framework of the Windows app | normalized/gpui-framework.md; locked crate is a fork, not retrieved |
| GPUI Kit README, release notes, crate docs | https://github.com/longbridge/gpui-kit/releases/tag/v1.0.0 | Longbridge | 2026-12-21 | gpui-kit 1.0.0 | official | component library | normalized/gpui-kit-1.0.md; 1.1.0 released 2026-12-21 |
| UniFFI manual, changelog, advisory | https://github.com/mozilla/uniffi-rs/blob/v0.32.2/CHANGELOG.md | Mozilla | 2026-12-21 | 0.32.2 | official | Rust-Swift bridge of the macOS app | normalized/uniffi-0.32.md; GHSA-mrxp-mvfr-53r7 is Kotlin only |
| Windows accessibility guidance | https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes | Microsoft | 2026-12-21 | Windows 10/11 | official | desktop UI standards | normalized/desktop-ui-windows.md |
| WCAG 2.2 and WCAG2ICT | https://www.w3.org/TR/wcag2ict-22/ | W3C | 2026-12-21 | WCAG 2.2 (2024-12-12), WCAG2ICT (2025-12-11) | official | desktop UI accessibility | normalized/desktop-ui-wcag.md |
| windows-rs 0.62 API and release notes | https://docs.rs/windows-core/0.62.2/windows_core/ | Microsoft | 2026-12-21 | windows 0.62.2, windows-core 0.62.2, windows-implement 0.60.2 | official | COM calls and `#[implement]` | `normalized/windows-rs-0.62.md`; 0.101 breaks COM impls; raw withheld |
| Windows COM apartments, in-process and DLL rules | https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-best-practices | Microsoft Learn | 2026-12-21 | unversioned Win32 docs (2024-02 to 2026-07) | official | dialog DLL, COM threading, DLL loading | `normalized/windows-platform-com-dll.md`; raw withheld |
| UAC, elevation, per-user COM, named pipes | https://learn.microsoft.com/en-us/windows/security/application-security/application-control/user-account-control/how-it-works | Microsoft Learn / MSRC | 2026-12-21 | Windows 10 and later as published | official | elevated helper, pipe servers | `normalized/windows-platform-elevation-pipes.md`; UAC is not a security boundary; raw withheld |
| IFileOperation, Common Item Dialog, verbs | https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ifileoperation | Microsoft Learn | 2026-12-21 | Windows Vista and later (flag minimums noted) | official | file operations, dialog stand-in, context menus | `normalized/shell-integration-operations.md`; raw withheld |
| Shell Launcher, default handlers, class merge, keyboard hooks | https://learn.microsoft.com/en-us/windows/configuration/shell-launcher/ | Microsoft Learn | 2026-12-21 | Windows 10 and later where stated | official | shell replacement, default file manager, shell guard | `normalized/shell-integration-replacement.md`; no official guidance for hand-set Winlogon Shell; raw withheld |

<!--
Reliability values:
- `official`           — upstream maintainer.
- `community-trusted`  — well-known maintained source.
- `community`          — other.
- `mirror`             — unofficial archive.
-->
