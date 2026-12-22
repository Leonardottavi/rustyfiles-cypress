---
id: root
tier: 2
kind: root
repo: crates
title: rustyfiles — a Rust file manager for Windows, with macOS and Linux work in the tree
owns:
  - root.menu
  - root.identity
  - root.subsystem-map
  - root.contribution-boundary
requires:
peers:
  - subsystem.app-ui
  - subsystem.app-features
  - subsystem.windows-integration
  - subsystem.process-boundaries
  - subsystem.core-data
  - subsystem.settings
  - subsystem.interface-texts
  - subsystem.archives
  - subsystem.ferry
  - subsystem.media
  - subsystem.cross-platform
  - subsystem.build-release
  - domain.file-management
  - domain.shell-integration
  - crosscut.trust-boundaries
  - crosscut.data-integrity
artifacts:
  - product/requirements.md
  - plans/objectives.md
  - plans/adopted-instructions.md
  - api/README.md
  - specs/index.md
  - plans/grill.md
  - sources/index.md
  - prompts/README.md
  - evaluations/README.md
load_when:
  - "what is rustyfiles, project overview, repository map, where does this live"
  - "which crate owns this, which subsystem, codebase tour, onboarding"
  - "upstream pull request, fork, contribution rules, branch for upstream"
  - "open findings, known problems, plan of record, is there a spec for this"
  - "product requirements, objectives, roadmap, non-goals"
est_tokens: 960
---

# rustyfiles

## What this is

A desktop file manager written in Rust. The Windows app draws with GPUI; the
macOS app is native AppKit over the same Rust core; a Linux port reuses the
Windows app's code. MIT licensed. What it is for: `product/requirements.md`.

## What you must know

- **Contribution rules live in `AGENTS.md`** (repository root), the project
  team's own file; where it and `CONTRIBUTING.md` differ, `AGENTS.md` is the
  stricter. Read it before changing code: this graph links to it and does not
  restate it. Rules an agent breaks most easily: never run `cargo fmt`; one
  change per pull request; nothing waits on the interface thread; try the app
  only in a copy with its own settings.
- **`origin` is a fork.** Upstream is `gelenmedya/rustyfiles`; `AGENTS.md`
  says to work from today's upstream `main`, not the fork's.
- **Tool files stay out of upstream pull requests** (`AGENTS.md`, "What goes
  into a pull request": no plans, notes or tool settings). This tree carries
  CYPRESS files (`docs/graph/`, `.cypress/`, the kernel in `CLAUDE.md`), so a
  branch meant for upstream must not contain the commits that placed them.
- **Knowledge home.** This graph is the maintained system. `docs/design/` and
  the other files under `docs/` are the project's own notes: evidence, checked
  against source before use.

### Subsystem map

A task that names a crate path without a node of its own lands here: open the
node this map names for it.

| Node | Paths |
|---|---|
| `subsystem.app-ui` | `crates/rf-app` interface, `themes/`, `themes.json` |
| `subsystem.app-features` | `crates/rf-app` behaviour: operations, search, DirectLook, updates, add-ons |
| `subsystem.windows-integration` | `crates/rf-win`, `crates/rf-startup`, `crates/rf-glass` |
| `subsystem.process-boundaries` | `crates/rf-dialog`, `rf-shellguard`, `rf-elevate`, `rf-launcher` |
| `subsystem.core-data` | `crates/rf-core`, `crates/rf-convert` |
| `subsystem.settings` | `crates/rf-settings`, and the rules for a new setting |
| `subsystem.interface-texts` | `crates/rf-i18n`, `crates/rf-app/locales`, `i18n_en.rs` |
| `subsystem.archives` | `crates/rf-archive` |
| `subsystem.ferry` | `crates/rf-nearby` |
| `subsystem.media` | `crates/rf-player`, `rustdecoder`, `rf-jxl`, `tools/gpustress`, `fuzz/` |
| `subsystem.cross-platform` | `macos/`, `crates/rf-mac`, `crates/rf-linux`, `packaging/linux` |
| `subsystem.build-release` | workspace manifests, `vendor/`, `.github/`, `packaging/`, `scripts/`, `tools/` |

`crates/rf-app` is one crate with two nodes: appearance and interaction go to
app-ui, what an action does goes to app-features.

## Leaves

- `product/requirements.md`: load when deciding what the product should do, or for whom
- `plans/adopted-instructions.md`: load when asking what became of the earlier `CLAUDE.md`
- `plans/objectives.md`: load when a task touches the goal of replacing Explorer
- `api/README.md`: load when looking for an observed contract and its owner
- `specs/index.md`: load when asking whether a behaviour has a spec
- `plans/grill.md`: load when looking for open findings or resuming work
- `sources/index.md`: load when checking where an outside claim came from
- `prompts/README.md`, `evaluations/README.md`: load when asked about AI features (none found)

## Sharp edges

- Changing a public item in a shared crate can break the macOS and Linux
  builds while every Windows check stays green (`subsystem.cross-platform`).
- `addons.json` and `themes.json` are read live from `main` by installed
  copies: a merge there reaches users without a release
  (`subsystem.build-release`).

## Where the code is

`Cargo.toml` lists the workspace members and the four excluded trees.

## Neighbours

Cross to the subsystem the map names. Cross to `domain.file-management` or
`domain.shell-integration` for vocabulary and invariants, and to
`crosscut.trust-boundaries` or `crosscut.data-integrity` when the change
touches untrusted input, privilege, or the user's files.
