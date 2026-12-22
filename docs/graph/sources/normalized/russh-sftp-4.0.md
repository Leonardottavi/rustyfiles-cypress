---
source-title: russh-sftp 4.0.0 client docs
source-url: https://docs.rs/russh-sftp/4.0.0/russh_sftp/client/
source-maintainer: AspectUnk
source-version-coverage: "4.0.0; collection behaviour read from master"
retrieved: 2026-12-21
license: see source
raw: withheld — the fetch tool returns a model summary; no page was held to snapshot
reliability: official
---

# russh-sftp 4.0.0 (client)

Other URLs: docs.rs/russh-sftp/4.0.0 `client/struct.SftpSession.html`, `client/fs/struct.File.html`,
`client/struct.Config.html`; https://raw.githubusercontent.com/AspectUnk/russh-sftp/master/src/client/session.rs;
https://github.com/AspectUnk/russh-sftp/commits/master (4.0.0 bump 2026-11-21);
https://github.com/AspectUnk/russh-sftp/security

## Facts
- `SftpSession::new(stream)` / `new_with_config`; API modelled on `std::fs`.
- `Config`: `max_packet_len` 256 KiB, `max_concurrent_reads` 16, `max_concurrent_writes` 16,
  `max_write_packet_len` 32 KiB, `request_timeout_secs` 10 (per request, from the time it is written).
  `set_timeout(secs)` also sets it.
- Server `limits@openssh.com` can only lower the packet length below the configured maximum (master).
- `File`: call `close` or `shutdown`. Drop does not await the reply and silently discards pending
  write errors and close status, so an unchecked drop after writing can hide a failed upload.
- `sync_all` reports success even when the server lacks `fsync@openssh.com` (nothing was synced).
- `SeekFrom::End` needs a remote size query.
- `rename` versus `posix_rename` (atomic replace; `Ok(false)` if unsupported).
- `fs_info`, `expand_path` return `Ok(None)` without the server extension.
- `read` loads the whole file into memory. `read_dir` collects every entry into one list with no cap
  seen (master), so a hostile server or huge directory costs unbounded memory (inference).
- Cancel safety is not documented.

## Advisories
None found: the repository publishes none and has no security policy; RustSec has no package page.
This is absence of a report, not an audit. No GitHub releases or changelog were retrieved, so the
3.x to 4.0.0 breaking changes are not recorded here.
