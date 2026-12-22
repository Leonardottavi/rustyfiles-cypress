---
source-title: Naming Files, Paths, and Namespaces (Win32)
source-url: https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file
source-maintainer: Microsoft
source-version-coverage: page updated 2025-04-11; current Windows
retrieved: 2026-12-21
license: see source
raw: withheld — Microsoft Learn terms were not checked for snapshot permission
reliability: official
---

# Windows naming rules a file writer must apply

## Names
- Reserved characters in a component: `< > : " / \ | ? *`, NUL, and codes 1-31 (the control codes
  are allowed only in alternate data streams).
- Reserved device names, also with any extension (`NUL.txt`, `NUL.tar.gz`): CON, PRN, AUX, NUL,
  COM1-COM9, LPT1-LPT9, and COM/LPT with superscript ¹ ² ³.
- Do not end a component with a space or period; the shell does not support it. A leading period
  is fine.
- Compare names case-insensitively by default (two archive members can collide).
- Long names may also have an 8.3 alias with `~`; do not assume it exists or does not.

## Paths
- `C:name` (no backslash) is relative to that drive's current directory, not absolute.
- `\name` is rooted on the current drive; `\\server\share` is UNC.
- MAX_PATH is 260; lifting it needs opt-in on Windows 10 1607 and later.
- `\\?\` turns off path parsing and normalization: `.`/`..` and trailing dots reach the file
  system as written. Use it only with already validated absolute paths.
- `\\.\` is the device namespace; never build it from external input.
