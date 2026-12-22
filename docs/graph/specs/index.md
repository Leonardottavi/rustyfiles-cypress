# Specs index

Growth (2026-12-21) wrote no spec: the behaviours worth a contract are listed as
candidates in [grill.md](../plans/grill.md) §16, and a spec is written through
`protocol.specify` when work reaches one of them. Five were written on 2026-12-22, all `draft`.

Searched by growth: `docs/graph/specs/`, and every tracked path containing `spec`, `adr`
or `rfc`. The only hit outside CYPRESS's own files is
`packaging/linux/rustyfiles.spec`, an RPM package file. `docs/design/*.md` and
`docs/nearby-protocol.md` are the project's own design and protocol notes. They
are evidence for a future spec and carry no executable contract.

| ID | Title | Status | Owner | Last reviewed |
|---|---|---|---|---|
| [SPEC-0001](SPEC-0001-custom-context-menu-commands.md) | Custom commands in the right-click menu | draft | architect | 2026-12-22 |
| [SPEC-0002](SPEC-0002-dock-left-edge.md) | The Dock on the left edge | draft | architect | 2026-12-22 |
| [SPEC-0003](SPEC-0003-recovery-after-a-crash.md) | Recovery after a crashing menu extension and after a shell fall-back | draft | implementer | 2026-12-22 |
| [SPEC-0004](SPEC-0004-dock-keyboard.md) | The Dock from the keyboard | draft | implementer | 2026-12-22 |
| [SPEC-0005](SPEC-0005-retry-failed-operation.md) | Try again on a failed file operation | draft | implementer | 2026-12-22 |

<!--
Status column mirrors each spec's frontmatter `status:` (single home is the
spec; this table is a rendered view). Values: draft | active | implemented |
back-written | open | deferred | hotfix | rejected | superseded | closed.
Regenerate this table from `python3 docs/graph/status-register.py --by-kind spec`
rather than editing it by hand. Add a row when a new spec is created here.
-->
