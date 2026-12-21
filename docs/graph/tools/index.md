# Tools index

The catalog of durable, reusable tools this project has built: real code
with a stable interface and a test, kept so the next session discovers and
reuses a capability instead of rewriting it from scratch. Each row links to
the tool's card, which records its invocation, interface, where the code
lives, and how it is tested.

Populated at canonize close-out, where the docs-librarian applies
`skill.toolcraft` (kernel §3.8), after any task that produced a durable tool.
Catalog durable tools only; one-offs stay disposable.
The tools the seed places in `docs/graph/` are described by seed skills
and need no row here; a plant can still write its own card for one.

| Tool | Card | What it does | Path | Owner | Stability | Last reviewed |
|---|---|---|---|---|---|---|

No row yet. The project's own scripts are reusable, but no test covers them
(searched the tree on 2026-12-21), and `toolcraft.durability-criteria` asks for
one.

<!-- Add a row each time the close-out catalogs a new tool card in this directory. -->

## Project scripts without a card

Use these instead of writing a new one. Each script's header is its
documentation. None was run during growth.

| Script | What it does | Watch out |
|---|---|---|
| `scripts/i18n_source.py [--check]` | brings `_source.json` up to date with the program's texts | without `--check` it rewrites the file |
| `scripts/i18n_check.py [codes]` | checks locale files for missing texts and changed placeholders | read-only |
| `scripts/i18n_todo.py <code>` or `--all` | lists what a locale still has to translate | writes to `target/i18n/` |
| `scripts/i18n_merge.py <code> <file> [--replace]` | checks translations and puts them into a locale | writes locale files, which are the maintainer's (`AGENTS.md`) |
| `scripts/i18n_audit.py crates/rf-app/locales` | lists texts left identical to English | read-only |
| `scripts/zed_themes.py` | rebuilds the community themes and their part of `themes.json` | network; what it writes reaches users once on upstream `main` |
| `scripts/install.ps1` | builds and installs for the current user | changes the real PC; never as a test |
| `scripts/msix-pack.ps1` | packs the Microsoft Store edition | uses the system temp folder unless `-Stage` is given |
| `scripts/vpk-sign.ps1` | replaces Velopack's launcher with ours | called by `vpk pack` in `release.yml`, not by hand |
| `tools/shot.ps1`, `tools/run-shot.ps1`, `tools/ui.ps1` | screenshot and drive a running rustyfiles | act on the real desktop |
| `tools/hybrid-bench.ps1` | measures GPU/CPU renderer switching and frame times | needs release builds of `rustyfiles` and `gpustress`; uses the system temp folder unless `-OutDir` is given |
| `tools/make_icon.py`, `tools/make_wordmark.py`, `tools/splash/make_splash.py` | make the icon, wordmark and splash images | not read further |
| `macos/build.sh`, `macos/tools/*`, `packaging/linux/build-*.sh` | build and package for macOS and Linux | only on that system (`subsystem.cross-platform`) |

## Blueprint, not built

A blueprint describes a tool that nobody has written. There is nothing to run.

| Blueprint | Card | What it would do here | State |
|---|---|---|---|
| test-hygiene-lint | [`test-hygiene-lint.md`](test-hygiene-lint.md) | read the Rust tests without running them and report four smells: identical bodies, the same expensive call repeated, expensive setup in each test, and a missing precondition that hides a check | not built; placed from the seed corpus on 2026-12-21 by the owner's choice |

What the card means in this repository, for whoever builds it:

- **Where the tests are.** Mostly inline `#[cfg(test)]` modules beside the code in
  `crates/*/src`, some in files of their own such as `machine_tests.rs`, and some
  in `crates/*/tests/`. Scanning only `tests/` folders would miss most of them.
- **Setup.** Rust's built-in test harness has no setup hook. Look for helper
  functions that the test bodies call.
- **Skips.** That harness has no skip call either. A guarded test prints a line
  and returns, so it counts as passed: `can_draw` in `crates/rf-glass/src/tests.rs`
  does this on CI and on a PC without a graphics adapter. The card's check for
  "zero skipped" in the report cannot see it; only the source can.
- **`#[ignore]`** is a different case: the harness reports those as ignored, and
  many here must stay so because they act on the real PC
  (`runbooks/verification.md`).
- A script would belong in `scripts/` or `tools/`. A new dependency needs asking
  first (`AGENTS.md`). The card's own paths (`skills/`, `protocols/`, `tool-corpus/`,
  `skill-corpus/`, `library-corpus/`) are the seed's, and the three corpora are not
  in this repository.

## Examined and declined

A candidate the close-out examined and did not build, because it has not
met `skill.toolcraft`'s recurrence threshold. The row keeps the next
session from re-judging it from nothing, and names what would change the
answer.

| Candidate | Where it ran once | Threshold not met | Event that would clear it | Decided |
|---|---|---|---|---|
| the `gate` shell function as a script with a test | `docs/graph/runbooks/verification.md`; tried on three harmless commands | no project gate has been run with it | the function is pasted for a third gate run, or a worker runs a row without it | 2026-12-21 |
