# Architecture

Diagrams, deep-dives, and long-form architecture notes that are too
detailed for `../plans/grill.md` §8 but referenced from it. They describe what
the source does; what it should do against an outside standard is in
`../best-practices/`.

| Leaf | Answers | Owning node |
|---|---|---|
| [process-topology.md](process-topology.md) | which program starts which, over what, with which rights | `subsystem.process-boundaries` |
| [windows-platform.md](windows-platform.md) | Windows versions, architectures, and what is written into Windows | `subsystem.windows-integration`, `expertise.windows-platform` |
| [github-actions.md](github-actions.md) | how the workflows fit together | `subsystem.build-release`, `expertise.github-actions` |
| [signpath.md](signpath.md) | how release files are signed | `crosscut.trust-boundaries` |
| [rustyfiles-web.md](rustyfiles-web.md) | what the app expects of rustyfiles.com | `subsystem.app-features` |

The subsystem map is in `../nodes/root.md`.
