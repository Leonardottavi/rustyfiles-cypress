# Command line of rustyfiles.exe

Owner: `subsystem.app-features`. Source: `crates/rf-app/src/lib.rs:1142-1361`,
one dispatcher over the arguments. Read, not run.

**Only the first argument selects a mode.** A flag in any other position is
ignored or taken for a path. Helper modes run and exit before the updater hook
(`installer::startup`), settings and logging; code added above that call skips
the updater's own hooks.

## For users and scripts

| Command | Effect |
|---|---|
| `<folder> [<folder>...]` | opens the folders, several as tabs; shell places and archives also work; a non-folder goes to Explorer |
| `/select,<file>`, `--select <file>`, `--select=<file>` | opens the folder with the file selected; a dashed form with no folder exits 2 |
| `convert <files...> --to <format>` | converts beside the originals and never replaces; exit 0 all done, 1 some failed, 2 bad command |
| `--state` | JSON of open folders and selection; exit 1 when not running or the setting is off |
| `--quick-search` | opens quick search |
| `--settings=<page>` | opens a Settings page |
| `--downloads` | opens the HyperDownload window |
| `--snip` | takes a screen snip |
| `--shell-restart [--log=<filter>\|off]` | restarts the shell host or the Dock |

`convert` options (`convert_cli.rs`): `--quality`, `--max`, `--metadata
remove|keep|nolocation`, `--first-frame`, `--separate`, `--dpi`; audio
`--bitrate`, `--rate`, `--channels`, `--bits`, `--no-tags`; video `--res`,
`--fps`, `--at`; tables `--semicolon`, `--compact`. The default for metadata is
remove.

## Between rustyfiles' own processes

Not for outside callers; they may change with any release.

| Flag | Role |
|---|---|
| `--directlook` | the preview program; takes `--msg`, `--look`, `--background`, `--parent` |
| `--pick <pipe>` | answers another app's Open/Save dialog |
| `--dock`, `--shell` | the Dock or shell host process |
| `--background`, `--no-window` | sign-in start; start without a window for the Dock's search |
| `--hd-follow=<gid>` | shows a download started from a browser |
| `--thumb-helper`, `--audio-helper`, `--convert-video-helper`, `--table-helper`, `--heif-worker` | one job in a process of its own |
| `--delete-shared-desktop <path>...` | elevated: deletes Public Desktop items |
| `--ime-settings`, `--open-with-folder`, `--cursor-blur`, `--update-splash`, `--win-e` | single-purpose helpers and starts |
| `--shell-probe`, `--bar-preview`, `--desktop-preview`, `--switcher-preview` | diagnosis and previews |

## Other programs

- `rustyfiles-shellguard.exe`: `--beside-guard <pid>`, `--check`, `--dry-run`,
  `--panic`, `--test-shell`. Unknown arguments are ignored on purpose, so that
  sign-in never ends without a shell (`crates/rf-shellguard/src/cli.rs`).
- `rustyfiles-elevated.exe`: exactly `install --user <sid>`,
  `uninstall --user <sid>` and `serve` (`crates/rf-elevate/src/lib.rs:462`).
- macOS: `rustyfiles --state` (`macos/Sources/RustyFiles/StateAPI.swift`).

## Environment

`RUSTYFILES_CONFIG_DIR` and `RUSTYFILES_MULTI_INSTANCE=1` isolate a test copy;
the second also turns off forwarding to a running window. `README.md`
("Environment variables") lists the public ones. Two redirect a download
catalogue in release builds: `RUSTYFILES_ADDONS_MANIFEST` (`addons.rs:542`) and
`RUSTYFILES_THEMES_MANIFEST` (`themes_market.rs:60`).
