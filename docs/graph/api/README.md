# Contracts observed in source

rustyfiles has no public server API. These are the interfaces that other
programs, other processes, other devices or remote hosts depend on, as read
from source on 2026-12-21. Nothing here was exercised.

| Leaf | Contract | Owning node |
|---|---|---|
| `cli.md` | command line of `rustyfiles.exe` | `subsystem.app-features` |
| `local-ipc.md` | pipes, events and helper protocols on one machine | `subsystem.process-boundaries`, `subsystem.windows-integration` |
| `nearby-protocol.md` | Ferry, between devices | `subsystem.ferry` |
| `web-endpoints.md` | formats of the catalogues and web requests | `subsystem.app-features` |

Not covered: the UniFFI surface of `crates/rf-mac`
(`subsystem.cross-platform`), Rust crate APIs, and registry entries
(`architecture/windows-platform.md`). Library facts are in `libraries/`. A behaviour
specification belongs in `specs/`; none exists for these contracts.
