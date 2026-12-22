---
id: subsystem.interface-texts
tier: 2
kind: subsystem
title: interface-texts — rf-i18n, the Turkish source texts, their English pairs and the locales
repo: crates/rf-i18n
owns:
  - interface-texts.writing-rules
  - interface-texts.lookup
  - interface-texts.translator-wiring
requires:
peers:
  - subsystem.app-ui
  - subsystem.cross-platform
  - subsystem.build-release
load_when:
  - "rf-i18n, i18n"
  - "interface text, UI text, translation text, UI translation, translate a text, change a translation, missing translation"
  - "button label, label a button, menu label, translate a label"
  - "Turkish string, Turkish text, English pair, typo in a text"
  - "interface language, language setting, locale file, locale fallback, right to left, RTL, Arabic, Hebrew, Persian"
est_tokens: 720
---

# interface-texts

## What this is

Every text a user reads, and how it becomes their language. The engine is `crates/rf-i18n`; the texts
and locales are files of `crates/rf-app`.

## What you must know

**Writing a text.**
- Write Turkish inside `t!("...")` and add the English pair to `crates/rf-app/src/i18n_en.rs`.
  Without Turkish, `AGENTS.md` ("Interface texts") says what to do.
- **The Turkish literal is the key.** Correcting a typo in it orphans the text in every locale and in
  the English pairs, so change the pair in the same edit and say so in the pull request.
- `crates/rf-app/locales/*.json` is the maintainer's: do not edit it. That pattern includes `_source.json`, and
  `CONTRIBUTING.md` leaves `scripts/i18n_*.py` to the maintainer. So a new text turns the `i18n-source` gate red
  until the maintainer brings the file up to date. Some contributors' commits did change `_source.json`; whether
  that is welcome is not recorded, so ask before doing it.

**Lookup** falls back from the locale to English to Turkish (`rf-i18n/src/lib.rs:360-380`). A text built
at run time matches on its shape (`td`, `:412-440`): an ending `(kod N)`, or else every part between `": "`
is looked up on its own and an unknown part stays as it is. A changed shape loses the translation.

**Setting the language.** Call rf-app's `i18n::set`, not `rf_i18n::set`. Only the first also hands the
translator to `rf-win` and `rf-archive` and turns the layout (`crates/rf-app/src/i18n.rs:8-14`).
`rf-mac` wires its own. A new shared crate with texts needs the same step; the first translator set in
a crate stays.

**Right to left.** Arabic, Hebrew and Persian mirror every window except the Dock's surfaces
(`i18n.rs:12-14`). The README and a comment in `rf-i18n` still say otherwise.

**Mac texts** are keyed in English, not Turkish.

**Checks.** The gates `i18n-source` and `i18n-check` are in `runbooks/verification.md`; the scripts
behind them are listed in `tools/index.md`. Both are owned by `subsystem.build-release`.

## Sharp edges

From static reading on 2026-12-21, not reproduced.

- `rf-i18n` reads `rf-app/src/i18n_en.rs` and `rf-app/locales` by path (`src/lib.rs:22`, `build.rs:10`):
  moving either breaks its build.
- Two dock texts have no English pair and show in Turkish: `dock/hyperisland/view.rs:129-130`.
- The `test-threads` feature makes the language per-thread in tests, but the number-format words in
  `rf-core` stay one value for the process.

## Where the code is

`crates/rf-i18n/src/lib.rs`, `crates/rf-i18n/build.rs`; `crates/rf-app/src/{i18n,i18n_en,rtl}.rs`,
`crates/rf-app/locales/`; `scripts/i18n_*.py`.

## Neighbours

- `subsystem.app-ui`: where the text is shown.
- `subsystem.cross-platform`: Mac texts and its translator.
- `subsystem.build-release`: the gates and scripts.
