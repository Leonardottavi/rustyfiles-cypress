# The rustyfiles.com contract

Owner: `subsystem.app-features`. Client side only, read on 2026-12-21 from
`crates/rf-app/src/bench_view.rs`; no request was made. The server's code is not in this repository.
The other hosts the app contacts are in [`../api/web-endpoints.md`](../api/web-endpoints.md).

## Two uses

| Use | How | Source |
|---|---|---|
| Short link for a speed-test result | the app sends a POST itself | `bench_view.rs:410` `short_link` |
| Website, help and result pages | opened in the user's browser | `settings_view.rs:7265,7351`, `macos/Sources/RustyFiles/SettingsView.swift:481` |

The add-on and theme catalogues are not on this site. They are files on `main`, read from GitHub.

## The short link

- `POST https://rustyfiles.com/api/r`, JSON, 5 s limit, User-Agent `rustyfiles/<version>`.
- Sent only from the result window's share and copy buttons (`with_link`), once per result; the answer
  is kept for that result.
- Payload (`share_payload`, `:305`): format version, app version, time, machine (`cpu`, `ram`, `disk`,
  `os`, `cores`), the measured times, and the names and versions of the compared file managers. No user
  name, computer name or path was seen in it.
- Accepted answer: status 200 with a `url` that starts with `https://rustyfiles.com/r/` and is at most
  16 characters longer than that. The check keeps a wrong answer from becoming the user's link.
- **Fallback:** any other outcome gives the long link, which carries the whole payload in the address
  (`share_link`, `:402`). The feature works with the site down.

The payload is therefore a contract with the site in two forms. A changed field must be understood by
the result page for both, and old long links stay in circulation.

## Sharp edges

Static reading, not reproduced.

- The request uses its own HTTP agent, not the shared one. What such an agent misses is in
  [`../libraries/ureq.md`](../libraries/ureq.md) §5. Behind a company proxy that puts in its own certificate
  it is likely to fall back to the long link (inference).
- `PRIVACY.md` says the browser opens the page for a shared link. It does not mention that the app
  sends the result to the site first. What this means for the user is in
  [`../legal/user-data-transmission.md`](../legal/user-data-transmission.md).

## Not recorded

The server's code, host and operator; how long results and request addresses are kept; rate limits;
how a stored result is deleted.
