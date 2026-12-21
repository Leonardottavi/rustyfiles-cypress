---
grown: false                       # set true by grow Phase 6; adopted plants stay false
plant:
  environment_class: real-production
  commit_attribution: none
  deliverable_language: en
  comment_language: en
---

<!--
Template: knowledge-graph/index.md
Lives at: docs/graph/index.md
Used: as Tier 1 — the hand-written map; the fallback the kernel's FIRST
MOVE names when the routed plan fails or looks wrong.
Keep it in sync as nodes are added; the linter treats anything listed
here as reachable.
-->

# The map: open when the route fails or looks wrong

<!-- pre-growth: grow removes this block -->
**Not grown yet.** Start from the installed `EXPERT_SEED_INSTALL_PROMPT.md`
(`/initialize` is only a tool adapter). `protocol.initialize` is the entry
fork: `protocol.grow` when there is source to scout, `protocol.from-scratch`
when the repository is empty.
<!-- /pre-growth -->

This is Tier 1, the only index, and the fallback map, not a first
read. The first move routes the task line instead (the kernel's FIRST
MOVE): the router suggestion the host injected, or

```sh
python3 docs/graph/graph-lint.py --plan "<your task>"
```

Open this page when the router fails, when a `!` notice leaves the plan
empty or wrong, or when the task explores the graph itself. Then match
your task against the triggers below, load the entry node plus the
transitive closure of its `requires:` edges, and load its `peers:` only
when the task crosses into them. `composes:` children are a menu, not a
closure: descend on a term of a child's `load_when:` or slug that the
parent lacks, never on body prose (`skills/context-router.md` §3).

If your hand-resolved node set disagrees with the routed plan, sharpen
the `load_when:` trigger at fault in the same commit. `--plan` is a
keyword heuristic; `skills/context-router.md` names the task kinds
where node ownership and this table outrank it.

## Start here by task shape

| Your task | Entry node(s) |
|---|---|
| "What is this? Where does X live?" | `root` |
| "Who should do this?" | `method.delegation`, then the agent it names |
| Preparing a pull request for upstream | `root`, then `AGENTS.md` at the repository root |
| Windows, views, themes, the Dock's look | `subsystem.app-ui` · `expertise.gpui` |
| A new setting, a Settings page, where a setting comes from | `subsystem.settings` |
| A text the user reads, its translation, right to left | `subsystem.interface-texts` |
| What an action does: file operations, search, DirectLook, updates, add-ons | `subsystem.app-features` |
| A Win32, COM or shell call; the Dock, tray, desktop or start-up code | `subsystem.windows-integration` · `expertise.windows-rs` · `expertise.windows-platform` |
| The Open/Save dialog DLL, shell guard, administrator helper, launchers | `subsystem.process-boundaries` · `crosscut.trust-boundaries` |
| Saved files other than settings | `expertise.local-state-files` · `crosscut.data-integrity` |
| Archives | `subsystem.archives` · `expertise.zip` · `expertise.sevenz-rust2` |
| Ferry, sending files between devices | `subsystem.ferry` · `expertise.quinn` · `expertise.rustls` · `expertise.mdns-sd` |
| SFTP | `subsystem.windows-integration` · `expertise.russh` |
| Video, audio, thumbnails of video, fuzz targets | `subsystem.media` · `expertise.filmcraft` |
| Picture decoding | `expertise.image` |
| Converters; sort, rename and organizer rules | `subsystem.core-data` |
| The Mac app or its bridge | `subsystem.cross-platform` · `expertise.swift` · `expertise.uniffi` |
| Linux | `subsystem.cross-platform` |
| Anything that copies, moves, deletes or extracts the user's files | `crosscut.data-integrity` · `domain.file-management` |
| Becoming the default file manager or the Windows shell | `domain.shell-integration` |
| Permissions, untrusted input, downloads, signatures, secrets | `crosscut.trust-boundaries` |
| An HTTP request or a new host | `subsystem.app-features` · `expertise.ureq` |
| "How do I build or test this?" | `subsystem.build-release` · `expertise.rust` |
| Release, CI, signing, packaging, dependencies | `subsystem.build-release` · `expertise.github-actions` · `expertise.velopack` |

## Method — how we work (machinery nodes, pre-filled; keep as installed)

The seed's method surface routes from here like any other knowledge.
Classify the task's tier first (kernel §0; depth: `method.tiers`), then
enter through the node that matches where the work stands. Full T3
sequence for new work: brainstorm → specify → grill → ingest-library →
test-first → verify → canonize → deliver.

| Where the work stands | Entry node |
|---|---|
| Which tier is this task? Execution paths | `method.tiers` |
| Who does this? Routing, model classes, briefs, delegation bounds | `method.delegation` · `method.delegation-model-classes` · `method.delegation-cycle-economy` · `method.delegation-briefs` · `method.delegation-sequencing` · `method.delegation-wave-integrity` · `method.delegation-bounds` · `method.delegation-continuation` |
| Goal vague or contested | `protocol.brainstorm` |
| Goal clear, no executable spec covers it | `protocol.specify` |
| Spec exists; need the plan-of-record | `protocol.grill` |
| Need a new spec and a new plan-of-record in one pass, or classify design latitude; ask only in doubt | `protocol.specify-joint-pass` |
| About to write or change code | `protocol.test-first` |
| Introducing or refreshing a dependency | `protocol.ingest-library` |
| Increment claims "done" — run the gates | `protocol.verify` |
| Marking work closed, or a gate found a bug no gate would have caught | `protocol.verify-new-gates` |
| A check disagrees with its subject, a refactor/migration must preserve behavior, or a known defect must be tolerated | `protocol.verify-disagreement` |
| A worker, gate, or delegation failed | `protocol.recover` |
| Task completing — persist knowledge + tools | `protocol.canonize` (doctrine: `skill.toolcraft`; author: `agent.tool-smith`) |
| Session ending — the summary | `protocol.deliver` |
| No project graph yet, or major drift | `protocol.initialize` — the entry fork; it selects `protocol.grow` here because there is source to scout |
| Project does not exist yet | `protocol.initialize` — the same fork, selecting `protocol.from-scratch` because the repository is empty |
| Loading context minimally | `skill.context-router` |
| Authoring or linting graph nodes | `skill.knowledge-graph` |
| Engineering and design posture — the why | `method.engineering-posture` · `method.minimum-sufficient-work` · `method.decision-economy` · `method.host-parity` · `method.bounded-execution` · `method.design-posture` · `method.restrictive-policy` · `method.maintenance-contracts` · `method.design-governance` · `method.stewardship-posture` · `method.secrets-posture` · `method.release-posture` · `method.incident-posture` · `method.contract-posture` · `method.security-controls` · `method.vcs-posture` · `method.prose-posture` |
| Prose a person will read: documentation, README, runbook, PR text, delivery summary, or a draft that reads like a model wrote it | `skill.humanizer` (procedure) · `method.prose-posture` (doctrine) |
| Fold lessons into the seed / carry the seed onto a plant | `protocol.harvest` / `protocol.graft` — user-sovereign: enter them only when the owner starts them; unprompted, only propose one |

Specialist agent nodes route by their own triggers; `method.delegation`
owns the roster table. The ids below are listed so graph-lint counts each
as a reachable entry point. Agents: `agent.orchestrator`,
`agent.architect`, `agent.implementer`, `agent.reviewer`,
`agent.tester`, `agent.security`, `agent.pentest`, `agent.reliability`,
`agent.data-ml`, `agent.product`, `agent.ui-ux-designer`,
`agent.docs-librarian`, `agent.research-scout`, `agent.devils-advocate`,
`agent.legal`, `agent.multi-agent-architect`, `agent.growth-orchestrator`,
`agent.growth-scout`, `agent.seed-installer`, `agent.tool-smith`.
Situational skills not routed above: `skill.adopt-existing` (adopting an
existing codebase), `skill.adr-writer` (recording a decision),
`skill.spec-author`, `skill.brainstorm-socratic`
(user-facing) and `skill.brainstorm-internal` (no user in the loop),
`skill.holistic-editing`, `skill.library-wiki`,
`skill.research-and-ingest`, `skill.validate-knowledge`,
`skill.test-first`, `skill.source-index` (questions about the code).
A corpus skill the owner placed with `install.sh --expertise` needs no
row here: its `origin: corpus@<version>` line is its entry point, and it
routes by its own `load_when:`. Drop that line to make the page the
plant's own, and list it here like any other node.

## The node table

Token costs are each node's own `est_tokens`; `graph-lint.py --plan` sums them.

### Root

| Node | Owns |
|---|---|
| `root` | what the project is, the subsystem map, the upstream boundary |

### Subsystems

| Node | Path | Notes |
|---|---|---|
| `subsystem.app-ui` | `crates/rf-app`, `themes/` | interface |
| `subsystem.app-features` | `crates/rf-app` | behaviour behind the interface |
| `subsystem.windows-integration` | `crates/rf-win`, `rf-startup`, `rf-glass` | everything that talks to Windows |
| `subsystem.process-boundaries` | `crates/rf-dialog`, `rf-shellguard`, `rf-elevate`, `rf-launcher` | code in other or separate processes |
| `subsystem.core-data` | `crates/rf-core`, `rf-convert` | shared rules, converters |
| `subsystem.settings` | `crates/rf-settings` | every setting: value, page, saving |
| `subsystem.interface-texts` | `crates/rf-i18n`, `crates/rf-app/locales` | texts and translations |
| `subsystem.archives` | `crates/rf-archive` | archive engines and extraction rules |
| `subsystem.ferry` | `crates/rf-nearby` | sending files between devices |
| `subsystem.media` | `crates/rf-player`, `rustdecoder`, `rf-jxl`, `tools/gpustress`, `fuzz/` | playback and decoders |
| `subsystem.cross-platform` | `macos/`, `crates/rf-mac`, `crates/rf-linux`, `packaging/linux` | macOS and Linux |
| `subsystem.build-release` | manifests, `vendor/`, `.github/`, `packaging/`, `scripts/` | build, CI, release |

### Domain and cross-cutting

| Node | Owns |
|---|---|
| `domain.file-management` | vocabulary and invariants of file work |
| `domain.shell-integration` | what Windows expects of a file manager or shell |
| `crosscut.trust-boundaries` | where untrusted input or privilege crosses; takes the security pass |
| `crosscut.data-integrity` | what protects the user's files and saved state; takes the security pass |

### Expertise

Each routes to its library page or standard and says when it is in play.

| Node | In play for |
|---|---|
| `expertise.rust` | any Rust change; how tests are written here |
| `expertise.swift` | the Mac app's Swift code |
| `expertise.gpui` | drawing, windows and components |
| `expertise.windows-rs` | calling Windows from Rust |
| `expertise.windows-platform` | Windows behaviour: shell, elevation, pipes, COM |
| `expertise.local-state-files` | any persisted file |
| `expertise.github-actions` | workflows |
| `expertise.velopack` | updates and installers |
| `expertise.ureq` | HTTP requests |
| `expertise.quinn` | Ferry's transport |
| `expertise.rustls` | Ferry's certificates and TLS |
| `expertise.mdns-sd` | Ferry's discovery |
| `expertise.russh` | SFTP |
| `expertise.filmcraft` | software media decoding |
| `expertise.image` | picture decoding |
| `expertise.zip` | ZIP files |
| `expertise.sevenz-rust2` | 7z files |
| `expertise.uniffi` | the Rust and Swift bridge |

### Leaves

Collections, each opened through the node that owns the leaf: `product/`,
`architecture/`, `api/`, `data/`, `design/`, `legal/`, `best-practices/`,
`libraries/`, `runbooks/`, `decisions/`, `specs/`, `plans/`, `tools/`,
`sources/`. `prompts/` and `evaluations/` record that the product has no AI
feature.

## Cost discipline

- A **change** task should load a handful of nodes. More means it is
  really several tasks; split it and say so.
- A **trace** may follow many nodes, all on one path.
- **To compare sibling subsystems, read the shared node** that owns what
  they share.
- Loading the whole graph is the most expensive way to know the least.

## When the graph is wrong

It will be; the code moves and the graph lags.

1. **A fact the graph states is settled**: use it. Where the
   session-start code-anchor line names a node's paths as changed, the
   code wins on facts there: fix the node in the same change (kernel §3.2).
2. **The node wins on contracts**: a code violation of a recorded
   contract is a bug, not a doc update.
3. When a task should have matched a `load_when:` and didn't, sharpen
   the trigger.
4. Run `python3 docs/graph/graph-lint.py` before committing. It enforces
   the contract in `_schema.md` ("The rules the linter enforces").
