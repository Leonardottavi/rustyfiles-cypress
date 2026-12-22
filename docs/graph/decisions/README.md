# Architecture Decision Records

Each non-obvious technical decision lives here as
`adr-NNNN-short-slug.md`, using `templates/adr.template.md`.

Numbers are monotonic. To replace a decision, write a new ADR with a
new number whose frontmatter `status:` is `accepted` and set the old
ADR's frontmatter to `status: superseded` + `superseded_by: ADR-NNNN`.
Status lives in frontmatter only (vocabulary: `../_schema.md`, "Lifecycle
status"); the `## Status` body section is a pointer. List open and
hotfix decisions with `python3 docs/graph/status-register.py --by-kind adr --open --hotfix`.

## Index

<!--
The Status column mirrors each ADR's frontmatter `status:` (the single home is
the ADR). Regenerate this table with
`python3 docs/graph/status-register.py --by-kind adr` rather than editing it
by hand; a hand-edited status here is a second home and will drift.
-->

| # | Title | Status | Date |
|---|---|---|---|
| [0001](adr-0001-vendored-velopack.md) | vendored-velopack | accepted | 2026-11-19 |
| [0002](adr-0002-ring-not-aws-lc.md) | ring-not-aws-lc | accepted | 2026-12-13 |
| [0003](adr-0003-static-c-runtime.md) | static-c-runtime | accepted | 2026-11-29 |
| [0004](adr-0004-own-launcher.md) | own-launcher | accepted | 2026-12-08 |
| [0005](adr-0005-one-elevated-helper.md) | one-elevated-helper | accepted | 2026-12-05 |
| [0006](adr-0006-shell-guard-program.md) | shell-guard-program | accepted | 2026-11-12 |
| [0007](adr-0007-dialog-dll-per-user-copy.md) | dialog-dll-per-user-copy | accepted | 2026-11-08 |
| [0008](adr-0008-settings-merge-save.md) | settings-merge-save | accepted | 2026-11-13 |
| [0009](adr-0009-own-file-engines.md) | own-file-engines | accepted | 2026-11-07 |

ADRs 0001 to 0009 record decisions the upstream project had already made, with only the reasons its
manifests, comments and commits give. They were written from source on 2026-12-21, and this plant's
owner has not ratified them.

Decisions seen in the source without a recorded reason have no ADR: the GPUI fork (its `FORK.md` is in
another repository) and `panic = "abort"` in release builds.
