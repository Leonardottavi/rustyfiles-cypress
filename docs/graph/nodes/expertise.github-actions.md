---
id: expertise.github-actions
tier: 2
kind: expertise
origin: project
title: github-actions — when GitHub Actions expertise is in play, and what it composes
owns:
  - github-actions.applicability
  - github-actions.composition
requires:
peers:
  - expertise.velopack
  - subsystem.build-release
  - crosscut.trust-boundaries
composes:
libraries:
artifacts:
  - best-practices/github-actions.md
  - architecture/github-actions.md
load_when:
  - "github actions, workflow file, workflow permissions, action pin, github token, runner, build cache, release job"
  - "signpath, signing request, release environment, winget release, virustotal scan, ci job"
  - ".github/workflows/*.yml, .signpath/*.xml"
est_tokens: 330
---

# github-actions — when this expertise is in play

## In play for

The eight workflows under `.github/workflows/`: checks on pull requests, the shared build cache, nightly fuzzing,
the tag-driven release with signing, its signing test, and the small automations.

## What goes wrong without it

- A tag publishes code that no runner tested, because the release workflow runs no tests.
- Signing is skipped without a failure when its token or policy variable is missing.
- An action on a movable tag runs beside the signing token or a write token.
- A value someone else can influence is expanded straight into a script.
- Release files are attached in an order that immutable releases would reject.

## Composition

Nothing: this is a leaf expertise.

## Version in play

Hosted service, not versioned. The pins of the actions are in the workflow files.

## Depth

The standard and this project's stance → `best-practices/github-actions.md` · how the workflows fit together →
`architecture/github-actions.md` · releasing by hand → `runbooks/release.md`
