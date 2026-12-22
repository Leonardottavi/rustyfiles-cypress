# Operations

rustyfiles is a desktop program. There is no server to watch: it runs on users'
PCs, and what can be observed is its log files, GitHub, and reports from people.
Read from the source on 2026-12-21; nothing here was executed.

## Boundaries

- Off limits: the user's own rustyfiles settings, `explorer.exe`, the shell
  setting in the registry, and anything needing administrator rights
  (`AGENTS.md`).
- Credentials: none are needed for local diagnosis. Release credentials:
  `release.md`.
- Logs are private. They sit on a user's PC and can name programs and files;
  what each one may contain has not been audited. Ask for the lines that matter,
  not the whole file, and never paste one into a public issue for someone.

## Where to look

| What | Where |
|---|---|
| User reports | GitHub issues, form `.github/ISSUE_TEMPLATE/bug_report.yml` |
| Security reports | GitHub private advisories (`SECURITY.md`) |
| Build, release and fuzz runs | GitHub Actions, `.github/workflows/` |
| Antivirus results for a release | end of its release notes (`virustotal.yml`) |

There are no dashboards.

## Alerts

None are defined in the source. A nightly fuzz failure uploads the crashing
input as `fuzz-crash-<target>`, but who is told, and how, is not recorded.

## Log files

`<settings>` is `%APPDATA%\rustyfiles` and `<local>` is
`%LOCALAPPDATA%\rustyfiles`. With `RUSTYFILES_CONFIG_DIR` set, both are that
folder; in a portable copy, both are its own `data` folder (not confirmed for
`shell-guard.log`).

| File | What it holds | Kept |
|---|---|---|
| `<settings>\rustyfiles.log` | warnings and errors, start and GPU notes | 1 MB, then one `.log.old` |
| `<settings>\crash.log` | each panic, with a backtrace | no size limit seen |
| `<settings>\shell-guard.log` | the shell guard's decisions | 200 KB, then one `.log.old` |
| `<local>\shell-startup.log` | the last start-up programs run in shell mode | written anew each run |
| `<local>\shell-timing.log` | shell start timing | written anew each start |
| `%LOCALAPPDATA%\rustyfiles\dialog.log` | which app asked for an Open/Save dialog, and the answer; not moved by the settings variable | 256 KB, then deleted and started again |

The elevated helper writes no log.

## More detail when needed

- `RUST_LOG=<filter>` for one run. For the shell host, which does not get that
  variable: `rustyfiles --shell-restart --log=<filter>`, and `--log=off` to
  stop. This restarts the running shell host or dock.
- `RUSTYFILES_TRACE_START`, `_TRACE_OPEN`, `_TRACE_LIVE`, `_TRACE_STALL`,
  `RUSTYFILES_LOOK_TRACE`, `_VIDEO_TRACE`, `_GPU_LOG`.
- `RUSTYFILES_TRACE_HANDOVER=<file>`. Give a path: the value `1` writes to the
  system temp folder.
- `rustyfiles-shellguard.exe --check` tests itself. `--dry-run`, with an optional
  `--simulate crash-loop|escape|user-exit`, prints what it would do and changes
  nothing (`crates/rf-shellguard/src/cli.rs`).

## Common failures

| Symptom | Likely cause | First check | Fix |
|---|---|---|---|
| Open/Save dialogs in other apps fail | rustyfiles' files were removed without an uninstall | is the program still there? | start rustyfiles again; if it cannot start, the command at `README.md`, "Open/Save dialogs in other apps fail or crash" |
| No folder opens | the same, with rustyfiles as default file manager | the same | the command at `README.md`, "No folder opens any more" |
| Sign-in keeps starting a broken shell | the `Shell` value is still set | `shell-guard.log` | the line `REPAIR_LINE` in `crates/rf-shellguard/src/messages.rs`, then sign out |
| Another app crashes when a dialog opens | our dialog DLL runs inside that app, and a panic in it ends the app (from static reading, not reproduced) | `dialog.log` | file it with the app's name; `subsystem.process-boundaries` |
| An update never arrives | automatic updates off, `RUSTYFILES_CONFIG_DIR` set, a Store copy, or no newer version | `rustyfiles.log`; Settings › About | depends on the cause |
| A user reports malware | a copy from a look-alike site (`README.md`, "Install") | where it was downloaded | point to the official sources |

The three registry fixes change a user's PC. The user runs them; an agent does
not.

## Outcomes that look wrong and are not

For releases: `release.md`. In CI, `check-linux-app` can be red inside a green
run (`continue-on-error`, `ci.yml:88-104`).

## What cannot be done here

Absent (2026-12-21), owner not recorded:

- **Crash reports from users' PCs.** `PRIVACY.md` states there is no telemetry.
  An incident starts when a person reports it.
- **Staged rollout or a remote off switch.** None was found in the update code.
  A release is offered to every copy on its channel.
- **Going back to an older version.** `rollback.md`.
- **A test of the released files.** `release.md`, "After the release".
