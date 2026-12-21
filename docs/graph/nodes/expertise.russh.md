---
id: expertise.russh
tier: 2
kind: expertise
origin: project
title: russh — when russh and russh-sftp expertise is in play, and what it composes
owns:
  - russh.applicability
  - russh.composition
requires:
  - expertise.rust
peers:
  - subsystem.windows-integration
  - subsystem.cross-platform
  - crosscut.trust-boundaries
composes:
libraries:
  - russh
artifacts:
load_when:
  - "russh, russh crate, russh-sftp, sftp, ssh, ssh key, sftp host key, known_hosts"
  - "sftp folder, sftp upload, sftp download, sftp connection, sftp password, sftp server"
  - "**/sftp.rs"
est_tokens: 310
---

# russh — when this expertise is in play

## In play for

SFTP folders in a tab: connecting, host-key checks, signing in, listing, and moving files up and down. One source
file serves Windows and Linux.

## What goes wrong without it

- A changed host key is offered to the user as new, which hides someone in the middle.
- An upload is reported as done although its last write failed, because the file was dropped, not shut down.
- An algorithm feature is removed, and older servers can no longer be reached.
- A step that changes the server is retried after a lost connection and runs twice.
- A server's file name is joined to a local path unchecked.

## Composition

Nothing: this is a leaf expertise.

## Version in play

`libraries/russh.md` §0.

## Depth

Pin, API used, idioms, sharp edges, upgrade path → `libraries/russh.md`. There is no best-practices page.
