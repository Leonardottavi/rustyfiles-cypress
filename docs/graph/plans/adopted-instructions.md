# Adopted instructions, awaiting migration into the graph

This project had its own root instruction file before CYPRESS was installed.
The seed kernel owns that path, so the previous body was replaced and preserved
as a timestamped backup. Its CONTENT has not been migrated: it is on disk and
out of force until someone puts it where the graph can route to it.

**Owner: `docs-librarian`.** For each entry below, read the backup and place
each instruction in the node that owns that kind of fact, then strike the row:

| The instruction is | Its home |
|---|---|
| a project fact (stack, layout, deployment, domain) | `docs/graph/nodes/` |
| a behavioural rule (how work is done here) | the owning `method/` node, or a deviation record |
| a workflow rule (branching, review, release) | `docs/graph/runbooks/` |
| a host requirement (a tool must be run a certain way) | the harness projection, and `method/delegation.md` if it bears on dispatch |
| obsolete | struck, with a line saying why |
| a duplicate of something the seed already says | struck, naming what it duplicates |
| in conflict with the seed | an open question for the owner — never silently resolved |

Nothing here is migrated automatically. An instruction someone wrote on purpose
deserves a reader, and guessing at its intent is how a project quietly loses the
rule it cared about most.

## Entries

- [x] ~~`CLAUDE.md.bak-20261221-211645`: replaced CLAUDE.md on 2026-12-21; not yet migrated.~~
  Struck 2026-12-21 as a duplicate: the backup holds one line, `@AGENTS.md`, and
  the new `CLAUDE.md` still imports that file on its first line.
- [x] ~~`CLAUDE.md.bak-20261221-222758`: replaced by a corpus-page placement on 2026-12-21.~~
  Struck 2026-12-21 as a duplicate: apart from line endings it is identical to the current `CLAUDE.md`.
