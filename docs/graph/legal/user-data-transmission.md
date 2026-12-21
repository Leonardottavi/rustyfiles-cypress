# User data leaving the machine: technical facts

What rustyfiles sends to other computers, when, and where the code does it.
Read from source on 2026-12-21; nothing was run and no traffic was captured.
This page draws no legal conclusion. Scope and missing instruments:
[index.md](index.md).

## Connections found

"In PRIVACY.md" compares the code with the table in `PRIVACY.md`. Paths are
under `crates/` unless another root is shown.

| Flow | What starts it | What is sent, to whom | Code | In PRIVACY.md |
|---|---|---|---|---|
| Updates | every 2 h while `auto_update` is on (the default), or the user's check | release and package requests to GitHub; the Store edition asks the Store | `rf-app/src/installer.rs:600`, `rf-settings/src/lib.rs:2496` | yes |
| Release notes for a downloaded update | an update was downloaded | request to `api.github.com` with the app version as User-Agent | `rf-app/src/installer.rs:203` (`learn_importance`) | host listed under updates |
| Add-on catalogue | opening the Add-ons page, installing, **and every 6 h while any add-on is installed** | request to `raw.githubusercontent.com` | `rf-app/src/addons.rs:21`, `rf-app/src/addons_page.rs:595` (`start_checks`) | partly: the background check is missing |
| Add-on star and download counts | the Add-ons page, when the kept numbers are old | requests to `api.github.com` with the app version as User-Agent | `rf-app/src/addons.rs:603`, `rf-app/src/addons_page.rs:143` | no |
| Add-on screenshots | opening an add-on's row | request to the address in the catalogue | `rf-app/src/addons_page.rs:424` | no |
| Theme store | the themes list on the Add-ons page; installing a theme | requests to `raw.githubusercontent.com` | `rf-app/src/themes_market.rs:13`, `:59` | no |
| Dock weather | Dock on, and a typed city or "Use my location" (both off by default) | the typed city, or the position rounded to two decimals, to Open-Meteo | `rf-win/src/weather.rs:23`, `rf-win/src/weather_location.rs` | yes |
| Dock calendar feeds | an address in `dock_calendar_url` (empty by default); at start and every 30 min | request to each address the user typed; the address itself can be a secret | `rf-app/src/dock/cal_feed.rs:148` | no |
| Speed-test link | a share, copy-text or copy-link button on the results | POST to `https://rustyfiles.com/api/r`, see below | `rf-app/src/bench_view.rs:410` (`short_link`) | no: the table says only the browser opens the page |
| Web search | the user picks "Search the web" | search text to the chosen engine, in the browser | `rf-app/src/quick_search.rs:871` | yes |
| Ferry | `ferry_enabled` (off by default) | mDNS on the local network: device id, name, OS, protocol version, visibility; files go directly to the other device | `rf-nearby/src/discovery.rs:56`, `rf-nearby/src/transfer.rs` | yes |
| Network places, FTP, SFTP | the user opens one | what that server needs, credentials included | `rf-win/src/ftp.rs`, `rf-win/src/sftp.rs` | yes |
| macOS updates and add-ons | update timer or user check; add-on list | requests to GitHub | `rf-mac/src/updates.rs`, `macos/Sources/RustyFiles/Addons.swift:17` | the table does not name platforms |

Every request that reaches a server also shows it the sender's IP address.

### Speed-test payload

`share_payload` (`rf-app/src/bench_view.rs:305`) builds JSON with the app
version, the time of the test, the CPU, RAM, disk, Windows version and core
count, the measured times, and the names and versions of the compared file
managers. The code comment says the result is stored on the site. If the site
does not answer in 5 seconds, the same payload is encoded in the link itself
(`share_link`, `:402`). The X, WhatsApp, Reddit and LinkedIn buttons put the
link in an address opened in the browser.

## Checked and not found

- No telemetry, analytics, crash-report upload or account code was seen in a
  search of URL and host literals in `crates/*/src` and `macos/Sources`.
  Add-on programs live in other repositories and were not read.
- `calendar` addresses are kept out of the log (`cal_feed.rs`, module header).
  They are stored as plain text in the settings file
  (`rf-settings/src/lib.rs:2096`).

## Not recorded

- What `rustyfiles.com` logs and how long it keeps a result: its code is not
  in this repository.
- Controller, processors, legal basis, retention, transfers outside the EU:
  no document in the tree states them.
- Whether the add-on, theme or calendar hosts keep request logs.

## Source on hand

The GDPR text was retrieved as background:
[normalized](../sources/normalized/user-data-transmission-gdpr.md), original
Official Journal text, corrigenda and amendments not retrieved. It has not been
applied to the facts above.

The mismatch between `PRIVACY.md` and the code is open in
[grill.md](../plans/grill.md) §12.
