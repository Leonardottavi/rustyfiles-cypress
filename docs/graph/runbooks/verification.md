# Verification

The verification gates for this project. Every gate has an exact
command and an expected outcome.

## Gates

List only the gates the project's blast radius calls for
(`test-first.proportionate-checks`); a row is added by owner decision.

Write each command so a failure prints the failing ids and a one-line
summary, leaves the full log on disk, and keeps its exit status through any
filter over its output (`verify.null-result`); the expected outcome names the
log's path. A command expected to run longer than a worker's prompt-cache
lifetime says `slow` in its expected outcome, so it runs detached and is
polled, or the lead runs it before the spawn (`toolcraft.bounded-execution`).

### The wrapper every row runs under

Each row starts with `gate <name>`. That is this function, for Git Bash at the
repository root. Paste it in the same call as the row. Without it the row stops
with `gate: command not found` and checks nothing.

```bash
gate() {
  local name=${1:?gate name} dir=target/gates scratch code; shift
  mkdir -p "$dir/scratch" && echo running > "$dir/$name.exit" || return 1
  scratch="$(cygpath -m "$PWD/$dir/scratch")"
  env TMP="$scratch" TEMP="$scratch" GIT_CEILING_DIRECTORIES="$scratch" "$@" > "$dir/$name.log" 2>&1
  code=$?; echo "$code" > "$dir/$name.exit"
  grep -E '^test .+ FAILED$|^error|^test result: FAILED' "$dir/$name.log" | sort -u | head -n 60
  tail -n 3 "$dir/$name.log"
  echo "gate $name: exit $code, log $dir/$name.log"
  return "$code"
}
```

- It prints the failing test ids and compiler errors, then the last lines. It
  returns the command's own exit status. The log is `target/gates/<name>.log`;
  `target/gates/<name>.exit` holds `running`, then the exit code, and is the
  completion marker for a detached run. `target/` is ignored by git.
- Tests and compilers write to the temp folder, so the wrapper points it at
  `target/gates/scratch`. That folder is inside this repository, and the
  ceiling variable stops `git` from finding this repository from a test's
  folder. Without it, `last_commit_for_repo_and_path`
  (`crates/rf-win/src/git.rs`) would see a repository where it expects none.
  Code that looks for `.git` itself (`repo_root`, same file) ignores the
  variable, so a test that fails only under the wrapper points here first.
- The wrapper was tried on 2026-12-21 with a passing command, a failing one and
  a `git` lookup. No row below was run with it.

### The rows

Every project gate but `worth-check` is `discovered, not executed` (2026-12-21): no pass is
claimed. Every package a row names exists in the tree. "This PC" is the
Windows machine the growth ran on.

| Gate | Command | Expected outcome | Trusted since |
|---|---|---|---|
| `test` | `gate test cargo test --workspace --no-fail-fast` | exit 0, no failing id; log `target/gates/test.log`; `slow`. From `.github/workflows/ci.yml:22`, with `--no-fail-fast` added so that every failing crate is named. Acts on the PC it runs on, see below | not recorded |
| `test-main` | `gate test-main cargo test --no-fail-fast -p rf-app -p rf-win -p rf-core` | exit 0; log `target/gates/test-main.log`; `slow`. From `AGENTS.md` and `CONTRIBUTING.md`. Narrower than `test`: it leaves out the other crates, the dialog DLL, the shell guard and the elevated helper among them | not recorded |
| `build-x64` | `gate build-x64 cargo build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher` | exit 0, no `error` line; log `target/gates/build-x64.log`; `slow`. The release build, `.github/workflows/release.yml:59`. CI builds only `rf-app` and `rf-dialog`, without `--locked` (`ci.yml:42`) | not recorded |
| `build-arm64` | `gate build-arm64 cargo build --release --locked --target aarch64-pc-windows-msvc -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher` | exit 0; log `target/gates/build-arm64.log`; `slow`. From `ci.yml:58`. Needs the Rust target and clang (for `ring`); this PC has no such target installed, and clang was found neither on the PATH nor in `C:\Program Files\LLVM` | not recorded |
| `linux-check` | `gate linux-check cargo check --locked -p rf-linux --target x86_64-unknown-linux-gnu` | exit 0; log `target/gates/linux-check.log`; `slow`. From `ci.yml:81`, on Ubuntu. The Rust target is installed on this PC; whether the check works from Windows is not recorded | not recorded |
| `deny` | `gate deny cargo deny check advisories licenses sources bans` | exit 0; duplicate versions are warnings only; log `target/gates/deny.log`. From `ci.yml:108-114`, rules in `deny.toml`. `cargo-deny` is not installed on this PC, and the check needs the network | not recorded |
| `i18n-source` | `gate i18n-source python scripts/i18n_source.py --check` | exit 0: `_source.json` holds every interface text; exit 1 when it is behind; changes nothing; log `target/gates/i18n-source.log`. From the script's header; not a CI step | not recorded |
| `i18n-check` | `gate i18n-check python scripts/i18n_check.py` | exit 0: no missing, unknown or empty text and no changed placeholder in any locale; log `target/gates/i18n-check.log`. From the script's header; not a CI step. Missing texts are the maintainer's work (`AGENTS.md`, "Interface texts") | not recorded |
| `worth-check` | `python3 docs/graph/worth-check.py` | **absent for Rust**, so its green says nothing here. The tool reads Python, TypeScript and JavaScript; on 2026-12-21 it exited 0 with `0 files read, 57 not checked (languages: rust)`. A reviewer judges by hand whether a new Rust test only reads back a literal. For a language it reads: exit 0, and a flagged test is kept with a `worth-check: keep — <reason>` line above it or was recorded in `docs/graph/worth-baseline.txt` | not recorded |

`Trusted since` is the date this gate was last shown to fail for the reason
it claims to guard against. A gate with no such date has authorized nothing,
whatever it has been printing.

### Checks that run only on another system

They are not rows, because this PC cannot run them as they stand.

| Check | Command | Where it runs |
|---|---|---|
| Linux library tests | `cargo test --locked -p rf-linux --target x86_64-unknown-linux-gnu` | Ubuntu, `ci.yml:83` |
| Linux app check | `cargo check --locked -p rf-app --target x86_64-unknown-linux-gnu` | Ubuntu with the packages of `ci.yml:88-104`. `continue-on-error`: a failure does not fail the run, so read this job on its own |
| Fuzzing | in `fuzz/`: `cargo fuzz run <target> -- -max_total_time=600 -rss_limit_mb=2048 -timeout=30`, targets `archive`, `jpeg_dc`, `media_duration`, `ical`, `textload` | nightly Rust on Ubuntu, every night, `.github/workflows/fuzz.yml` |
| Proofs | `cargo kani -p rf-core` (from `crates/rf-core/src/proofs.rs:1`) | Ubuntu, job `kani` of `fuzz.yml` |
| macOS bridge tests | `cargo test --manifest-path crates/rf-mac/Cargo.toml` (inferred, declared nowhere) | a Mac; not in CI |
| macOS app self-test | run the app with `RF_SELFTEST=1` (`macos/Sources/RustyFiles/SelfTest.swift`) | a Mac; not in CI |

### Before running the test gates

- `test` acts on the real PC. Some tests write scratch keys under the user's
  `HKCU`, and some shell guard tests start processes and create events
  (`crates/rf-shellguard/tests/real_procs.rs`, `real_link.rs`,
  `real_escape.rs`).
- One shell guard test writes a real key under `HKCU`, Explorer's own mark that
  this session's start-up programs have run: `startup_mark_tests` in
  `crates/rf-shellguard/src/win/procs.rs`. A signed-in session normally has the
  mark already, and Windows drops it when the session ends. Only `test` runs
  it; `test-main` leaves that crate out.
- Do not run the `#[ignore]`d tests as a gate. Several switch the Wi-Fi off and
  on, use the real Recycle Bin or open windows; their reasons say "run by hand".
- Speed tests depend on the machine. Run a failing one alone before believing
  it, and never loosen its limit (`AGENTS.md`, "Building and trying").
- A failing test is run on a clean `main` first. If it fails there too, name it
  as pre-existing and leave it (same section).

### Known holes in these gates

- `release.yml` runs no tests, and CI runs only on a pull request or by hand.
  A tag can publish code that no runner tested.
- `container_robust.rs` in `crates/rustdecoder/tests/` skips when `ffmpeg` is
  missing. It was not found on this PC's PATH, so a green `test` here says
  nothing about damaged video files.
- The fuzz targets call only `rf-archive` and `rf-core`. The video decoders and
  the JPEG XL code have none.
- `deny` reads the root workspace. `crates/rf-mac/Cargo.lock` and
  `fuzz/Cargo.lock` appear unchecked (from static reading, not reproduced).
- The tests of `vendor/velopack` are outside the workspace, so `test` does not
  run them.
- No gate covers formatting or clippy. The tree is not formatted with rustfmt:
  never run `cargo fmt` (`AGENTS.md`).

### When a gate is found to have been vacuous

A gate discovered to have been wired to the wrong artifact, run against an
empty input set, or otherwise incapable of failing was never working, and every
green it reported was a claim about nothing. Record the finding next to the
gate, where its next reader looks:

- Gate: `<name>`, vacuous from `<when it was introduced or last verified>` to
  `<when it was caught>`
- How it passed without asserting: `<the wiring, the empty input set, the
  stale artifact it was reading>`
- What the greens in that window did and did not cover: `<the property nobody
  was checking>`
- Re-established by: `<the planted violation that turned it red, dated>`
- What else reads the same way: `<any gate sharing the wiring, input set or
  assumption: checked, or recorded as not checked>`

Then move this gate's `Trusted since` to the new date.

### When a gate is always red for a reason unrelated to what it guards

Why this is a defect and when to file it: the chronic red in
`protocol.verify`, Workflow item 5. Record it here, next to the gates. None is
recorded; the runs so far are under "Per-increment records".

- Chronically red: `<gate>`: red since `<when>` for `<reason unrelated
  to the property>`; owner `<who>`

## Per-increment records

### Increment Explorer-replacement directive (2026-12-22)
- Local build needs, on rustc 1.99: `RUSTC_BOOTSTRAP=1` and
  `RUSTFLAGS="-C target-feature=+crt-static -Zcrate-attr=feature(drop_guard,trim_prefix_suffix)"`
- Baseline of record (`cargo test --workspace --lib --bins --tests --locked`): 6913 passed, 4 failed
  (three PDF tests, `git::tests::last_commit_for_repo_and_path`), 86 ignored
- Gates: same command after the last change. Final run (`target/audit/w12-test.log`): 7016 passed, the 4 baseline failures, 87 ignored; the release build after the last source edit passes.
- The run before it (w11) gave 7015 passed, the 4 baseline failures and 87 ignored. It does not cover the last three
  fixes: dialogs on the desktop, held Enter, network working folder. Neither does the last release build, which passed
  (`target/audit/release.log`).
- `fastcopy` journal tests now take turns. They share one journal folder, and one test could fail with "in use by
  another process" while another was reading it.
- Flaky, seen in some full runs, passed alone: `recycle::tests::checked_delete_never_treats_an_unavailable_drive_as_success`,
  `dc_thumb::tests::the_gate_lets_in_no_more_than_the_limit_and_gives_places_back`
- Linux: `cargo check` of `rf-app` for the Linux target finished on this PC, with stand-in C tools
  (`target/audit/fc-linux-app.log`). It checks the Rust code only
- Absent: ARM64, Linux and macOS builds; example programs (`play_window` link error); any look at the new
  interface in a window; a real elevated start; a Windows 11 run; an independent review of the
  last three fixes

#### Performance

The first comparison of the original (`2f98b869`) with the changed tree, 2026-12-22. Both are release builds.
They ran in turns on a folder of 20,000 files, five runs each after one discarded warm-up. Medians:

| Measure | Original | Changed |
|---|---|---|
| Window has its title | 93 ms | 94 ms |
| CPU time, start and first 15 s | 0.19 s | 0.20 s |
| CPU time over the next 30 s, idle | 0.000 s | 0.000 s |
| Private memory | 71 MB | 71 MB |
| Threads | 53 | 53 |

- No difference shows. That supports "no slower in this run", not "faster".
- The runs were unattended at 5 in the morning. The display may have been off or locked, which was not
  checked, so the cost of drawing may be missing.
- The title was polled about every 20 ms, so smaller differences do not show. A title does not prove that the
  list is complete.
- Script and raw values: `target/perf/measure.ps1` and `target/perf/runs.csv`, ignored by git.

### Increment <title> (YYYY-MM-DD)
- Baseline of record: `<the tree unmodified: each check already failing
  before this increment, by name>`
- Gates: `<name>`: PASS or the failing ids
- Pre-existing, named and not absorbed: `<each failure this increment
  found and did not cause, reproduced, left untouched>`
- Absent / carried (recorded, not faked green): `<each check not run or
  weaker than it should be, and why, including "not verified against a
  running system" where that holds>`
- Mutation register (where mutation was run): `<mutants killed / alive>`;
  control `<the mutant that must stay alive, and did>`; withdrawn
  `<any mutant ruled out, and why>`

<!-- Append a section per increment as it ships. -->
