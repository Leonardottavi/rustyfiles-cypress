# Web request and catalogue formats

Which hosts the app contacts, and when, is owned by `subsystem.app-features`
("Connections the app opens"). This page holds the formats. The project's own
site is described in `architecture/rustyfiles-web.md`, and what the data means
for a person in `legal/user-data-transmission.md`. Read from source on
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

## Speed-test link

POST `https://rustyfiles.com/api/r`, JSON, 5 s limit (`bench_view.rs:410-432`).

- Sent (`share_payload`, `:305`): format version, app version, time, results,
  and a machine description with processor, memory, disk, system and cores.
- Used from the answer: status 200 and a `url` that begins
  `https://rustyfiles.com/r/`. Anything else gives a long link that carries the
  result in itself.
- A comment in the source says the site stores the result. How long: not
  recorded.

## Other services

GitHub Releases is read through Velopack (`installer.rs:339`). Open-Meteo:
`crates/rf-win/src/weather.rs`. Calendar feeds are iCalendar, https or webcal
only (`dock/cal_feed.rs:139`). Their formats belong to those services.

## Sharp edges (static reading, not reproduced)

- Add-on integrity rests on a hash from the same catalogue as the URL; there is
  no signature, and `http` URLs are accepted (`addons.rs:745`).
- `RUSTYFILES_ADDONS_MANIFEST` and `RUSTYFILES_THEMES_MANIFEST` replace the
  catalogue address in release builds too (`addons.rs:542`,
  `themes_market.rs:60`).
