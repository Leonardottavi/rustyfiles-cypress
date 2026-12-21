# Web request and catalogue formats

Owner: `subsystem.app-features`. This page holds the formats. Which hosts the app
contacts, when, and what that shows about the user are in
`legal/user-data-transmission.md`. The project's own site, with the speed-test
link, is `architecture/rustyfiles-web.md`. Read from source on
2026-12-21; no request was made. Paths are under `crates/rf-app/src/`.

## Catalogues (read from `main` on `raw.githubusercontent.com`)

A field without "required" may be missing. Installed copies of every version
read the same file, so a required field must not be removed or renamed.

**`addons.json`** (`addons.rs:21-93`): `addons[]` with required `id`, `name`,
`version`, `license`, `source`; optional `files` (a map from processor or
platform, such as `x64`, `arm64`, to a file), `extension` (a file),
`experimental`, `by`, `author`, `icon`, `summary`, `description`, `usage`,
`screenshots`. A file is `url` and `sha256`, both required, and `size`. The list
may be at most 1 MB.

**`themes.json`** (`themes_market.rs:20-50`): `themes[]` with required `id`,
`name`, `version`, `file`; optional `author`, `by`, `appearance`, `description`,
`colors`, `preview`. The id becomes a folder name: at most 64 letters, digits,
`-` or `_`.

A download whose SHA-256 differs from its entry is refused (`addons.rs:799`,
`themes_market.rs:95`).

## Other services

GitHub Releases is read through Velopack (`installer.rs:339`). Open-Meteo:
`crates/rf-win/src/weather.rs`. Calendar feeds are iCalendar, https or webcal
only (`dock/cal_feed.rs:139`). Their formats belong to those services.

## Sharp edges (static reading, not reproduced)

- What the SHA-256 check does not prove is in `crosscut.trust-boundaries`.
- `RUSTYFILES_ADDONS_MANIFEST` and `RUSTYFILES_THEMES_MANIFEST` replace the
  catalogue address in release builds too (`addons.rs:542`,
  `themes_market.rs:60`).
