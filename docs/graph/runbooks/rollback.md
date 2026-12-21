# Rollback

**No rollback procedure exists in this project** (absent, 2026-12-21; owner not
recorded). Searched for "rollback", "roll back" and "downgrade" in `README.md`,
`CONTRIBUTING.md`, `SECURITY.md`, `docs/` (without `docs/graph/`), `.github/`,
`packaging/`, `scripts/` and `macos/tools/`: nothing. This page states what the
source says about going back, and invents no steps.

## What to do instead

Fix forward: ship a newer version (`release.md`). `SECURITY.md` works this way
too: only the latest release gets fixes. `method.incident-posture` §1 holds the
general rule. Any reversal waits for a person who names the release and the
intent.

## Why going back does not work by itself

- **The app only moves up.** An update is offered only when its version is
  strictly newer (`crates/rf-app/src/installer.rs`, test comment on channel
  switches). Velopack can go down with `AllowVersionDowngrade`; no code in
  `crates/` sets it.
- **Taking a release down does not reach copies that already updated.** They
  stay on the bad version until a higher one is published.
- **Other channels move on their own.** winget gets a pull request for each
  release. Scoop, Homebrew and the Microsoft Store have no procedure in this
  tree.
- **Settings may not go back cleanly.** The new version migrates
  `settings.toml` when it loads it, and nothing in the source describes the way
  back. Keys the older version does not know survive its saves. It may still
  not read a saved theme appearance that holds such a key
  (`subsystem.settings`, "Sharp edges").

Not recorded: whether installing an older `Setup.exe` over a newer copy works,
and what deleting a GitHub release does to later delta packages.

## Add-ons and themes

`addons.json` and `themes.json` are read live from upstream `main`, so restoring
the previous entry with a new commit changes what users are offered next. What
that does to an add-on already installed is not recorded.

## User data

There is no server and no central data, so there is no data restore to run. The
app takes no scheduled backup of a user's settings. An unreadable
`settings.toml` is set aside and defaults are used (`rf_core::backup_corrupt`);
that is a safety copy, not a backup. See `crosscut.data-integrity`.

## What has to exist before a rollback can be written

Each needs the one before it. All absent (2026-12-21), owner not recorded.

1. A decision on what "back" means here: a downgrade for installed copies, or
   only stopping the offer of a bad release.
2. A record, for each release, of the previous good version (the form is in
   `release.md`).
3. A trial on a test PC: install the new version, go back to the previous one,
   and check that settings, the Open/Save dialogs and the shell setting work.
4. The tested steps written here, with the time they took.

## Records

### Rollback <date>
- Trigger: `<what failed>`; chosen over fixing forward because `<why>`
- Release and channels affected: `<...>`
- Approved by: `<person>`
- Outcome: `<result>`

<!-- Append per rollback. -->
