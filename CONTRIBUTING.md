# Contributing

## Once per clone

```sh
moai merge-driver --install     # resolve issues.jsonl per issue
scripts/install-git-hooks.sh    # pre-push and prepare-commit-msg
```

Neither is committed — git reads merge-driver commands from config, and hooks
live outside the working tree — so a clone that skips these behaves exactly as
before. They are a safety net, not a rule.

The installer puts in two shims:

- `pre-push` refuses a tag that disagrees with `Cargo.toml`
- `prepare-commit-msg` adds `Executed-By: Name <email>` when `MOAI_ACTOR` is set,
  so `git log` shows which commits an agent ran. The tracker's journal already
  records who, but that lives in `.moai`; a trailer is the cheapest way to say
  the same thing where git itself keeps it. Merge and squash commits are left
  alone, so is an amend that already carries the line, and so is a message you have
  not written yet — a plain `git commit`, and a `-v` one whose diff sits below the
  scissors line, both get their template back untouched.

Each shim keeps a hook that is already there: it moves it to
`<name>.moai-before` and calls it first, so lefthook, husky or your own script
keeps working. `scripts/install-git-hooks.sh --uninstall` puts it back.

The shims are thin, and they block in exactly two cases: the hook that was there
before one of them fails, or a tag disagrees with `Cargo.toml`. Missing tools, a
missing checkout, a check that runs long, a trailer that could not be written —
all pass. Pushing and committing should not be blocked by the tooling's own
circumstances, and the release workflow measures the tag again where it actually
matters.

## Build and test

```sh
cargo build --release      # target/release/moai
cargo test --workspace     # 1,500+ tests, a few seconds
cargo clippy --all-targets --workspace -- -D warnings
cargo fmt --all --check    # or `cargo fmt --all` to fix
```

The repository is a Cargo workspace: the root package is `moai`, and
`crates/moai-gantt` is a member. A bare `cargo test` or `cargo clippy` in the
root covers `moai` alone, so pass `--workspace` to check what CI checks.

**Do not add `--release` to tests.** `[profile.release]` sets `lto = true`, so
every one-file change re-runs the LTO link and a rebuild goes from seconds to
minutes. CI has five jobs: one runs clippy and the tests on the dev profile,
one works out whether anything outside the docs changed, one builds the crate
with the `rust-version` written in `Cargo.toml`, one runs clippy and builds the
tests on Windows without running them, and the last builds the release binary
and checks it against the 30 MiB budget. The first and the last are the checks
that branch protection on `main` requires; the other three are not. The last
three skip on a pull request that touched documentation alone and show as
skipped - not failed - and a skipped required check still counts as passing,
so a docs-only pull request is not held up.

There are no dev-dependencies, and that is deliberate: `tests/cli.rs` runs the
real binary through `CARGO_BIN_EXE_moai`. A test harness that drags in
dependencies blurs the premise that this is a tool installed into someone else's
repository.

Every process started through `tests/cli.rs::isolated()` receives a user config
fence private to its test thread. The fence and files written beside its default
config are removed when that thread ends, including after a panic unwinds.
`config_of(&cmd)` returns the fence path when a test needs to inspect those
files. A helper thread that a test spawns gets a fence of its own, so helper
threads that must share config files are given the test thread's
`config_of(&cmd)` as `MOAI_CONFIG`; a value set after `isolated()` takes
precedence over the default fence. Any other explicit `MOAI_CONFIG` lies outside
the fence, so put it inside a scratch directory the test owns, or what is
written beside it outlives the test. `HOME` is `<fence>/home`: commands in one
test thread share it, and other test threads get separate homes. It is removed
with the fence on success or panic. `home_of(&cmd)` returns that path. A helper
thread that needs the test's home must receive it explicitly; a later `HOME`
override takes precedence and must point inside a scratch directory the test owns.

Clippy runs with `-D warnings`. Lints this project deliberately carries are
listed under `[workspace.lints.clippy]` in `Cargo.toml`, each with the reason it is there.
Add the reason when you add a line — an `allow` without one cannot be judged
later.

`cargo fmt --all --check` runs in CI, before clippy and the tests. The width is
set in `rustfmt.toml`, which also records why that value and not the default.

**The toolchain is pinned in `rust-toolchain.toml`**, so rustup builds this
repository — and formats and lints it — with the version written there, and your
`cargo fmt` gives what CI sees. Without the pin CI ran on whatever stable the
runner shipped that week, and rustfmt moving a line it has never touched turned
someone else's pull request red. Bumping the pin is its own commit: change the
channel and carry the `cargo fmt --all` it causes in the same commit, never
mixed with a change to the code. `rust-version` in `Cargo.toml` is a separate
claim, and the `msrv` job proves it: that job reads the line and builds the
crate with exactly that toolchain, so bumping the line moves what CI walks.

The whole repository was formatted in one commit. `git blame` can step over it
so that it points at the commit that actually wrote each line, but git only
reads that list from config, and config is not committed — so turn it on once
per clone, the same as the `.moai` merge driver:

```sh
git config blame.ignoreRevsFile .git-blame-ignore-revs
```

A clone that skips this is no worse off than before; `blame` just stops at the
formatting commit.

## The library

The `moai` package has a library target, `src/lib.rs`, next to the binary. `src/main.rs`
only calls `moai::run()`. The library is there so that a later daemon can run the same
code in one process. It is not a published API.

**What is public.** These modules are `pub`:

- `model`, `fail`, `config`, `query`, `report` and `store`
- `held`, `i18n`, `nav`, `tz` and `user_config`, because the public signatures of the
  first six name types from them (`i18n::Lang`, `tz::Zone`, …)
- `read_marks` and `style`, because `user_config` names types from them
  (`read_marks::Skipped`, `style::Hue`)

The last two groups come from `cargo clippy --lib -- -W unnameable_types`: open each
module it names, and run it again until it names none. The lint is off by default, so
run it by hand when a public signature changes.

Everything else stays inside the crate, and so does every `pub(crate)` item inside these
modules. `tests/lib_api.rs` calls the library the way another crate would, and it names
all thirteen modules. If a change closes one of them, or something that test uses, the
test stops compiling.

What the open surface does not give you:

- `archive` stays private. The CLI's `ready`, `prime`, `status` and `show` read archived
  rows as context. On a tracker that has run `moai archive`, the library's answers can
  differ from the CLI's: a milestone whose members were archived shows as an empty `todo`.
- Some public items point at items that stay `pub(crate)`. `i18n::fill` asserts in a
  debug build that every place is filled, and its way out, `fill_lax`, is closed.
  `report::stats::of` takes `Work` values read from notes, and `model::parse_work` is
  closed.
- `cargo doc` shows `report::status` and `report::status_with_archive`, but they exist
  only under `cfg(test)` and `cfg(doc)`. Call `report::status_unjudged`, then
  `StatusReport::judged`.
- The lints see less. An exported item counts as used, so `dead_code` no longer reports a
  `pub` item in these modules that lost its last caller, and `#[expect(dead_code)]` on one
  fails CI. Clippy's `avoid-breaking-exported-api` (on by default) also stops
  `wrong_self_convention`, `enum_variant_names`, `upper_case_acronyms` and four more lints
  on those items.

**Writing through the library.** `Repo::with_write` takes the lock, reads the file again
inside it, checks the rows that changed, writes them, and appends the journal entries
the closure returns. The rest is the closure's job, as it is in each command:

- Stamp `updated_at` on each row you change, with `Issue::settle`. `with_write` does not,
  and then `--since` and `[NEW]` miss the change.
- Mint ids inside the closure, from the `reserved` set it receives. `Load::reserved_ids`
  does not hold archived ids, so an id from it can collide with an archived row.
- Return only `create`, `status`, `note` and `rm` entries, and only for what you did.
  `with_write` checks the email of an entry, not its kind.
- Open the tracker with `Repo::open` or `Repo::find`. `Repo::at`, `Repo::find_here` and
  `Repo::seen_from` skip the linked-worktree redirect, so a write through them lands in
  the worktree's own `.moai`. `seen_from` is for reading only.

**There is no version promise.** The public surface follows the internal code: a
refactor may rename, move or close any of it, and the version number does not change
for that. `CHANGELOG.md` announced the library once and otherwise lists what a person
using the binary sees. A third-party tool integrates through the CLI's `--json` output
today, and through the API a later daemon will serve. It does not link this crate.

**It is not safe in a long-running process yet.** The library was cut out of a binary
that runs one command and exits, and it still depends on that. These are the places we
know of. The list is not complete:

- `src/store.rs` collects notices in process-wide statics (`MOVED`, `CLIMBED`, `TALLY`,
  `MISSED`, `NOTED`, `UNREAD`, `UNREAD_NOW`). `run()` reads them once, at the end, and
  then the process exits. Nothing empties them. In a process that serves many requests,
  they only grow, and the notices of one request come back with every later one.
- `INVOKED`, the directory the first call started in, is a `OnceLock`. `run()` sets it
  once, and the pick-up marks of every later write use it. Without `run()` it stays
  empty, and a write marks the linked worktree the `Repo` was opened from, if any.
- `src/cmd/mod.rs` keeps `PARTIAL` and `EXIT` in process-wide statics. Only `init`
  resets `PARTIAL`, and nothing resets `EXIT`, so after one partial run every later
  `run()` ends in failure. `cmd::run` empties `AFTER` after each command, but two
  commands at the same time share it.
- `src/lib.rs` keeps the language of its own end-of-run warnings in a `OnceLock`
  (`LANG`). Command output takes its language from `cmd::Ctx`, which each call makes.
- The working directory belongs to the process. `-C <dir>` and the hook (the `cwd` in
  its input) call `std::env::set_current_dir`, and `Repo::find` reads
  `std::env::current_dir`. Every thread moves with it.
- `Repo::find_from` and `Repo::open` read `MOAI_HERE`, `model::now` reads `MOAI_NOW`,
  `model::actor` reads `MOAI_ACTOR` (then `git config`), and the time-zone code reads
  `TZ` and `TZDIR`. A caller cannot give these per call, and in edition 2024
  `std::env::set_var` is `unsafe`.
- `run()` and the hook set anstream's color choice for the whole process.
  `style::paint` always writes escape codes, and only anstream streams remove them.
- Some caches live as long as the process: `worktree::is_bare` (failed probes too), the
  hook's `PICKS_READ` and the image queue `image::term::DRAW`.
- `run()` parses the process arguments, installs a panic hook for Antigravity hooks that
  it never removes, and calls `std::process::exit(1)` when stdout fails. Some commands
  write warnings to stderr directly.
- A command (`cmd::*::run`) returns finished output lines (`R<Vec<String>>`), not data.

Moving that state into a per-call context changes logic, so it is its own epic, with
the same gates as below. Until it is done, do not build a daemon on this crate.

**The one exception is the crate-internal request entries** (`cmd::request::read`,
moai-5n6m.m0b, and `cmd::request::write`, moai-3hgm.25e). `read` runs `status`, `ready`,
`prime`, `show`, `stats` and `project ls`, and `write` runs `add` (and the typed `add`s),
`mv`, `edit`, `note`, `defer`, `rm` and `link`, for one request, through the same
`cmd::*::run` functions the CLI calls. Both are safe to call from several threads at once:

- It does not move the working directory. The request names its project root, and the
  read path asks `side::cwd()` instead of `std::env::current_dir`. The answer is what
  `moai -C <root> --json <command>` gives when run from that root.
- The notices, the partial flag and the climbed and unread places of that request go
  into its own `side::Side`, which the entry hangs on the calling thread for the length
  of the call. So do what a write leaves behind: the chosen exit code (`EXIT`), the
  carried-row tally (`TALLY`), the missed and noted journal lines (`MISSED`, `NOTED`) and
  the worktree redirects (`MOVED`). The answer carries the messages the end of `run()`
  would print, in its order, and the exit code it would choose. `projects::each` hands
  the `Side` to the threads it starts. Without a hung `Side` (the CLI) every one of them
  goes where it went before, so CLI output is unchanged.
- A write request has no stdin and no argv. With a `Side` hung, a `-` in a text field is
  that text, reading stdin (`add --from -`) is refused at once, a plan file is not read,
  and `refuse_if_flag_like` does not run (it scans the process arguments).
- The language, the time zone and the actor come with the request. A language or time
  zone the request leaves out still comes from the environment and the user config. An
  actor it leaves out comes from the project's git config only: with a `Side` hung,
  `model::actor` skips `MOAI_ACTOR` (moai-3hgm.k7s), which belongs to whatever shell
  started the process, not to the request.
- The caller makes one call per request and does not start threads of its own that call
  into moai inside it. Anything called outside the entry still uses the process-wide
  state listed above. The write path still reads `MOAI_NOW` from the process
  environment. It does not read `MOAI_HERE`: with a `Side` hung, `store::here_wanted`
  is false (moai-3hgm.puw), so a request to a linked worktree goes to the main
  checkout's tracker. It records no session pick-ups: the process's
  `CLAUDE_CODE_SESSION_ID` belongs to whatever shell started it, not to the request.

**How a refactor that must not change behaviour is gated.** The split into library and
binary merged only after three tools in `scripts/` reported no change. Use them again for
the next refactor of this kind:

```sh
base=$(git merge-base develop HEAD)
# build the binary at $base in a scratch place, and delete it afterwards
scripts/bindiff.py --old <old moai> --new target/release/moai        # hand-picked cases
scripts/bindiff_fuzz.py --old <old moai> --new target/release/moai   # random command lines
scripts/bindiff.py latency --old <old moai> --new target/release/moai -n 300
scripts/check-refactor.py --base "$base" --head <last gated commit> --mode surface
```

- `bindiff.py` runs about 500 cases, each in English and in Korean, plus one `moai web`
  round in each language. For each case it compares stdout, stderr, the exit code and
  every file the command wrote, byte for byte.
- `bindiff.py latency` prints the median start-up time of each binary and always exits
  0. Compare the numbers yourself; it gives no verdict.
- `bindiff_fuzz.py` reads the command tree from `--help` and builds random command
  lines: 10,000 per language by default, about 5 minutes. A seed and a case number
  reproduce one case (`--seed S --case K`).
- **Run each tool with the same binary as old and new first.** It must report 0
  differences, or the tool cannot be trusted.
- The tools fix the causes of noise instead of hiding output: the clock (`MOAI_NOW`),
  the environment, the paths and the file times. They hide only values that change by
  design: newly minted ids, the nanosecond counter in the hook's pick records, and the
  web port and server pid.
- `check-refactor.py` checks commits, so it refuses a dirty working tree. Both modes
  accept new files in `scripts/`, refuse every other line (comments too), and refuse any
  change to the files they freeze (`surface`: `build.rs`, `Cargo.toml`, `Cargo.lock`,
  `src/id.rs`, `src/scratch.rs` and `src/git_leaks.rs`). The lists name the files of
  this library's two epics, so change them in the script before the next refactor.
  - `skeleton` (epic `moai-72qj`) accepts the move of `src/main.rs` into `src/lib.rs` and
    a `[lib]` section with `doctest = false`. It needs Python 3.11 or later. It cannot
    pass again: the `src/main.rs` it compares against is now the seven-line shim.
  - `surface` (epic `moai-50p5`) accepts `mod x;` → `pub mod x;` in `src/lib.rs`,
    `pub(crate)` → `pub`, a new `tests/lib_api.rs` and edits to `CONTRIBUTING.md`.
  - `moai show` finds neither epic: PR #72 dropped its tracker rows before the merge.
    `git show 468080df^:.moai/issues.jsonl` still holds them and their members.
- A commit that changes only comments does not pass `surface`. Give `--head` the last
  commit before it, and check that commit apart: every `+` and `-` line of `git diff -U0`
  is a comment, each file keeps its line count (a panic message carries its line
  number), and the release binary stays the same byte for byte.
- To regenerate `docs/cli.md` with both binaries, call each by the name `moai`. The
  `Usage:` line prints the name the binary was started as.

## The web page

`moai web` serves a page built from `web/`, a TypeScript project (the Saycode
panel, taken as a base). The built bundle is committed under `src/web/dist/` and
compiled into the binary, so a plain `cargo build` needs no node.

- Change `web/`, then rebuild the bundle with node 22: `scripts/gen-web.sh`.
  Commit the source and the bundle in the same commit
- `cargo test` runs `tests/web_bundle.rs`, which fails when the committed bundle
  was not built from the sources in `web/` (it compares a hash of them, so it
  needs no node). CI's web job rebuilds it on a clean machine and catches the
  same drift, plus a bundle built with another node
- The page's own tests: `cd web && npm ci && npm run typecheck && npm test`
- The page reads what moai answers and decides nothing itself, so its test data
  is this binary's answers: `cargo build && MOAI=target/debug/moai
  scripts/gen-web-fixtures.sh` rewrites `web/tests/fixtures/moai/`.
  `the_web_fixtures_match_the_binary` fails when a change to a command's JSON
  leaves them behind
- `web/UPSTREAM.md` says which Saycode panel commit the page came from and what
  was changed since; read it before pulling a newer panel in
- The server side is `src/web/`; its error codes live in `src/fail.rs`

## Developing on Windows

Windows is a release target (`x86_64-pc-windows-msvc`, and
`aarch64-pc-windows-msvc` cross-built on the x64 runner), and you can build, test
and keep developing on it.

`scripts/windows-dev.ps1` gets a clean machine ready and is safe to run again:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\windows-dev.ps1
```

- It looks for Git for Windows, the Visual Studio C++ build tools (the `ring`
  crate builds C with `cl.exe`) and rustup. **It installs nothing**: what is
  missing is printed as a `winget` command for you to run (or, for a Visual
  Studio that is already installed, its installer's `modify` command), and it
  stops there
- On an ARM64 machine it looks for the ARM64 build tools and `clang` instead —
  the host target there is `aarch64-pc-windows-msvc`, and `ring` builds its C
  for that target with `clang` from `PATH`. Visual Studio's clang component
  does not put itself on `PATH`; when it stands, the script names the directory
  to add. It reads the machine's architecture, so an x64 PowerShell running
  emulated there gets the same check
- rustup reads `rust-toolchain.toml` and fetches the pinned toolchain for the
  host target by itself; the script only checks `cargo --version`
- It runs `cargo build --release`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test --no-fail-fast`, prints one line each (plus the
  `test result: FAILED` line of every test binary that failed), and keeps the
  full output in `target\windows-dev\*.log`. `-SkipTest` stops after clippy, `-SkipBuild`
  only checks the tools
- It installs the merge driver with the `moai.exe` it just built
  (`merge-driver --install --as <that path>`), so keep that build where it is or
  install again with a path that stays. `-SkipDriver` leaves it out
- It never edits `PATH`, the registry or anyone's config

`.ps1` files in this repository are ASCII only — Windows PowerShell 5.1 reads a
script without a BOM in the system code page, and `install_ps1_is_ascii` holds
the line.

### What to check on a real machine

The container that builds this repository cannot run these. Check them on
Windows and leave what you saw on the issue with `moai note <id> '…'` — the
command, what it printed, and the Windows and PowerShell versions
(`$PSVersionTable.PSVersion`):

- `moai-j9gv.4c1` — which shell Claude Code starts hooks with; whether Git's
  `sh` can exec `'C:/…/moai.exe'` as the merge driver records it; whether the
  hooks' `${TMPDIR:-/tmp}` is writable
- `moai-j9gv.3fl` — `moai update --dry-run`, one real upgrade, and that
  `moai.exe.old` is gone after the next install
- `moai-j9gv.ukd` — installing with `install.ps1`, and that a tampered zip or a
  missing `SHA256SUMS` is refused
- `moai-j9gv.ae7` — the test failures counted under wine (about 150); count them
  again with `cargo test --no-fail-fast` (the script runs that) and note the
  summary lines
- `moai-l3pp` — `SPC n` with `code --wait`, and with Git's `nano.exe` from
  PowerShell and from Git Bash, on a profile whose temporary directory holds a
  space or `'`: the jot comes back. A temporary directory on a share
  (`\\server\…`) with `code --wait` is a known gap (review `moai-j9gv.8oh`)
- `moai-uwzg.q1j` — the ARM64 build is cross-built on the x64 runner and never
  run there: on ARM64 Windows, `install.ps1` from the native PowerShell installs
  `aarch64-pc-windows-msvc`, and that `moai.exe --version` starts on a machine
  without the Visual C++ redistributable

## If you change a command's help

`docs/cli.md` is generated from `--help`, and a test compares the two. When you
change help text, or add or remove a command, regenerate and commit it:

```sh
cargo build --release && scripts/gen-cli-docs.sh
```

A reference written by hand drifts from the binary, and a reference that has
drifted is worse than none at all — a reader trusts it and types what it says.
So the words live in one place and that file is a copy of them.

## What a change looks like

Work is tracked in `.moai/issues.jsonl`, in this repository, with this tool.
These commands write to it, so they are for maintainers with push access — from
a fork, describe the issue in the pull request instead and a maintainer will
file it:

```sh
moai status                  # start here
moai ready                   # what can be picked up
moai mv <id> in_progress --from todo
```

Put the issue id in the **commit subject**: `fix(view): stop wrapping at 80 (<id>)`.
`moai show <id>` finds a commit by reading ids out of subjects — nothing is
stored, so a rebase or a squash cannot make it stale. In the body, only lines
starting with `Refs:`, `Closes:` or `Fixes:` count.

Write commit messages about **why**, not what. The diff already says what. If a
decision should not be reverted later, the reason belongs in the message.

One commit is one thing. A change made in response to review is its own `fix:`
commit, and a review point you decided not to act on gets a sentence saying why.

## Pull requests

- Say what changed, why, and how you verified it.
- Do not include changes to `.moai/` — that directory is this repository's own
  tracker, and CI rejects external pull requests that touch it. Describe the
  issue in the pull request instead and a maintainer will file it.
- New commands are caught by the tests that sweep every command for `--json`
  support, so add the command and let the test tell you what it wants.
- **Open it against `develop`.** `main` takes no direct push and no pull request
  from anywhere but `develop` — branch protection holds the first, and a step in
  `ci-gate` holds the second, because GitHub has no rule that pins the source
  branch of a pull request. `main` carries one commit per release that way, and
  its history reads as the distance between two releases.

## Releasing

```sh
git -C .worktrees/milestone-<id> merge --no-ff develop -m "merge: take develop into milestone/<id>"
cargo test                                        # in .worktrees/milestone-<id>
git merge --no-ff milestone/<id> -m "merge: <milestone title> (<id>)"   # in the root, on develop
moai archive --dry-run                            # preview closed bundles eligible to move
moai archive                                      # refresh .moai/archive/<year>.jsonl
git add .moai/archive                             # a new year's file is not tracked yet
git commit -m "chore(tracker): archive closed bundles" -- .moai/   # the journals' notes too
scripts/bump-version.sh --next                    # prints 0.2.0 and why; writes nothing
scripts/bump-version.sh auto                      # Cargo.toml, Cargo.lock, CHANGELOG.md
git commit -m "chore(release): 0.2.0" -- Cargo.toml Cargo.lock CHANGELOG.md
scripts/release-post/compose.py v0.2.0 --out release-posts/v0.2.0   # the Discord post, from the section auto just opened
release-posts/v0.2.0/make.sh                      # a screen changed? its pictures, copied from v0.24.0/make.sh
scripts/release-post/post.py release-posts/v0.2.0 --preview /tmp/post.html   # look at it before it goes out
git add release-posts && git commit -m "docs(release-posts): v0.2.0" -- release-posts
git push origin develop
gh pr create --base main --head develop --title "v0.2.0"   # merge it, no squash
# an admin approves "tag on merge" in Actions (environment release);
# v0.2.0 is tagged on main's merge commit and the release workflow runs:
# it builds, releases, then posts release-posts/v0.2.0 to Discord
git worktree remove .worktrees/milestone-<id>     # once the release is out
git branch -d milestone/<id>
rm -rf /tmp/cargo-target/milestone-<id>
```

**A milestone's work waits on its own branch until the release** (moai-nvju,
2026-10-08). Work inside a milestone branches from `milestone/<id>` and merges
back into it, not into `develop`. The branch is raised from the local `develop`
when the milestone's first epic is sent, by the worker that receives it, and it
is checked out in a long-lived worktree at `.worktrees/milestone-<id>` because
the root stays on `develop`:

```sh
git worktree add -b milestone/<id> .worktrees/milestone-<id> develop   # no branch yet
git worktree add .worktrees/milestone-<id> milestone/<id>               # branch, no worktree
git worktree add -b worktree-<epic> .worktrees/<epic> milestone/<id>    # an epic of it
git -C .worktrees/milestone-<id> merge --no-ff worktree-<epic> -m "merge: … (<epic>)"
```

The epic's merge runs in the milestone worktree, after checking that it still
stands on `refs/heads/milestone/<id>`; a conflict there is aborted, resolved in
the epic's worktree after taking the milestone branch in, and merged again. Work
outside every milestone — a `p0` hotfix — branches from `develop` and merges
into `develop`, as before. The milestone branch takes `develop` in **once, at
the release**, before `auto` — the first three lines of the block above, left
out when the release has no milestone branch — so
the changelog `auto` reads holds the milestone's entries, and anything that
landed on `develop` meanwhile, a `p0` included, ships with it. Conflicts are
resolved in the milestone worktree, never in the root. If an epic needs a fix
that landed on `develop` earlier, the milestone branch takes `develop` in at
that moment instead of waiting. After the release the milestone worktree and
branch are removed.

**Nothing is rebased or squashed on the way in** — epic branches and the
milestone branch go in with `git merge --no-ff` as they stand. `moai show <id>`
finds an issue's commits by the id in their subject and a squash folds them
away; a review's fixes stay as their own `fix:` commits; and a rebase changes
the merge hashes that `Report-checked:` notes point at. Rewording a subject on
your own unshared branch before its review starts is fine; never during one.

**Each release is announced on Discord** (moai-hwl4, 2026-10-25). The post lives in
`release-posts/<version>/` and goes in before the tag, so the tag carries it:

    post.md            the message — big changes first, then fixes; one line each
    media/01-keys.png  then one message per picture or clip, in name order
    media/01-keys.md   the line under that picture (optional)
    make.sh            how the pictures were made, so they can be made again

`compose.py` writes `post.md` from that version's changelog section: an entry's bold
lead, or its first sentence without the aside, six per group and the rest left to the
release notes. Edit it if it reads badly — it is in English, like the Discord server.
**A release that changes what the explorer or `moai web` shows carries a picture**
— a screenshot, a clip, or both — and it is made before the tag, since the tag
posts what is committed (moai-r96m, 2026-10-25: v0.24.0 announced the new gantt
in text alone and was posted again). `compose.py` says so in one line on stderr
when a big change names the explorer, `moai tui`, `moai web` or a `SPC` key and
`media/` holds no picture; it only tells, and the exit code stays 0.
Record the scene with `scripts/site-demo` and take it with `shot.mjs`, which draws
the frame the homepage uses and puts a box around what changed — `--mark <text>`,
`--line <text>` for a whole line, `--select <css>` on a web page. A `-o` ending in
`.webm` takes a clip of the scene instead. `release-posts/v0.24.0/make.sh` (a TUI
scene with a clip) and `release-posts/v0.23.0/make.sh` (a shell scene) are the
patterns to copy. Playwright is not a dependency of this repository; pass it in with
`NODE_PATH`, as `scripts/site-demo/record-web.mjs` does.
Rebuild the site media with `scripts/site-demo/record-site.sh <dir>`; it leaves out
`tui-team.cast`, the partly manual scene from `record-team.sh`.
The README cannot play a cast, so after a rebuild bake the two it shows into animated
SVGs with `scripts/readme/cast-svg.mjs` (no dependencies):

```sh
for c in tui-tour tui-lifecycle; do
  node scripts/readme/cast-svg.mjs site/assets/media/$c.cast .github/readme/$c.svg --title 'moai tui'
done
```

The release workflow posts it once the GitHub release is out (`discord.yml`, skipped
for a pre-release such as `-rc.1`). With no `post.md` committed it posts the text alone,
composed from the changelog. The webhook is the repository secret
`DISCORD_WEBHOOK_URL` (Settings → Secrets and variables → Actions); without it the
job prints what it would have sent and stays green. To post a release again, or one
that went out before this — v0.23.0 was the first — run it by hand:

```sh
gh workflow run discord.yml -f version=v0.2.0                # post it
gh workflow run discord.yml -f version=v0.2.0 -f dry_run=true   # print what it would post
gh workflow run discord.yml -f version=v0.2.0 -f start=3        # a run that stopped after message 2
```

A run that fails part way says how many messages went out and where to start again,
so a retry does not post the first ones twice.

Before `auto`, the `moai-wiki` skill's sweep can be called once: it walks the work
closed since the last tag and lists the wiki pages it left behind. It is not a
gate — nothing waits on it, and a release goes out whatever it finds.

**The changelog picks the number.** `auto` reads the headings under
`[Unreleased]` that hold entries. Before and after 1.0 alike, `Fixed` and
`Security` alone make a patch release, and any `Added`, `Changed`, `Deprecated`
or `Removed` makes a minor one — a change in behaviour is not a fix. So the call
you make is which heading an entry goes under, and the script counts the number
from there: two people, or two agents, releasing the same changelog get the same
version. A heading it does not know, or an `[Unreleased]` with no entry under a
heading, stops it with nothing moved. A lead paragraph above the first heading —
0.1.2 gathered its breaking changes there — is left out of the count, so every
entry goes under a heading as well. It never picks a major version and does not
judge whether a removal or a change in behaviour breaks anything, so a release
that needs a major version gets it explicitly from a person (moai-gq98.0d9).
`minor`, `patch` or an explicit version can also be supplied where the rule does
not fit.

**The tag goes on the merge commit in `main`, not on the tip of `develop`.**
`main` is what a release is cut from, and a tag on `develop` would build
something that is not what `main` holds. **Merge that pull request, do not
squash it** — `moai show <id>` finds an issue's commits by the id in their
subject, and a squash folds 400 subjects into one body where nothing reads them.

**Nobody types the tag; an admin approves it** (moai-i5so, 2026-10-23). When a
pull request from `develop` is merged into `main`, `tag-on-merge.yml` first
reads the merge commit. If the tag `v<Cargo.toml version>` already exists, the
merge did not bump the version, and nothing is asked. If `CHANGELOG.md` has no
section for that version, the run stops before anyone is asked. Otherwise it
waits on the `release` environment. Once an admin approves, it tags the merge
commit and starts `release.yml` and `smoke.yml` on that tag. It starts them by
`workflow_dispatch` because a tag pushed with `GITHUB_TOKEN` does not trigger
other workflows' `push: tags`, so the release workflow itself is unchanged.

The approval lives in the repository settings, not in this file: under
Settings → Environments → `release`, the admins are the required reviewers.
Leave its deployment branches unrestricted. The job runs on a `pull_request`
event, so its ref is not `refs/heads/main`, and a rule naming `main` keeps the
job from starting. If that environment is missing or loses its rule, GitHub runs
the job without asking. So the job's first step reads the run's approvals and
stops unless an admin approved for `release`. An empty setting means no tag, not
an unapproved release.

The tag is what the release workflow trusts, so the pre-push hook and the first
job of the workflow both check the tag against `Cargo.toml` before anything is
built. The script deliberately neither commits nor tags: if one hand wrote both
values there would be nothing left to check them against. A tag made from
`Cargo.toml` always passes that check, so on the automatic path three other
things carry it. An admin's approval stands where a person read the version.
That version's section must already be in `CHANGELOG.md`, which `auto`
opened, or the run stops. And the tag must not exist yet.

If the approval was rejected or the run failed before tagging, tag by hand as
before. The pre-push hook and the guard still check it, and the push itself
starts `release.yml` and `smoke.yml`:

```sh
git fetch origin && git tag v0.2.0 origin/main
git push origin v0.2.0
```

If the run made the tag but a workflow did not start, do not push the tag again.
It already exists. Start the workflows on it instead:

```sh
gh workflow run release.yml --ref v0.2.0
gh workflow run smoke.yml --ref v0.2.0
```

For the very first release the bump script has nothing to move — `Cargo.toml` is
already at `0.1.0` — so rename the `[Unreleased]` heading in `CHANGELOG.md` to
`## [0.1.0] - <date>` by hand and add a fresh empty `[Unreleased]` above it. The
merge into `main` then tags it like any other release.

A `v*` tag builds `x86_64-unknown-linux-musl`, `aarch64-apple-darwin`,
`x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`, publishes the two
`.tar.gz` archives and the two Windows `.zip` archives with `SHA256SUMS`, `install.sh` and `install.ps1`, and takes the release
notes from that version's section of `CHANGELOG.md`. The Windows builds link the
C runtime statically (`.cargo/config.toml`). A new target is a row in the
release matrix, a line in one installer's platform table, and a
`target_os`/`target_arch` pair in `latest::SERVED` and the tests' `served()` —
`the_install_table_and_the_release_matrix_name_the_same_targets` and
`served_names_the_targets_the_release_matrix_builds` fail until they all agree.
`install.ps1` stays ASCII-only, because Windows PowerShell 5.1 reads a script
without a BOM in the system code page.

## Updating pstack

moai carries upstream pstack (`github.com/cursor/plugins`, MIT) under `vendor/cursor-plugins/` at the commit `PIN` names. Moving the pin is by hand: nothing runs on a timer, and `cargo test` never fetches. The script needs `python3`, `git` and the network.

```sh
python3 scripts/sync-pstack.py --check            # does the copy still match PIN and MANIFEST.tsv? writes nothing
python3 scripts/sync-pstack.py --check --offline  # the same against the disk alone, no network
python3 scripts/sync-pstack.py <commit>           # copy that upstream commit (--latest takes the head of main)
cargo test                                        # the drift tests say what the adapter must answer
```

- `--check` exits 1 when something differs. Exit 2 means the run stopped (a bad path, the size budget, a missing piece, a git failure). `--self-test` runs the script's own checks and needs no network.
- The script rewrites the whole directory: `PIN`, `MANIFEST.tsv` and every embedded file, byte for byte. A hand edit does not survive. Do not touch the files by hand.
- After a sync, `cargo test` goes red where upstream's text moved under the adapter: a Cursor word the adapter does not answer, a quoted phrase in its table of differences that is gone upstream, a command it names that no longer exists, a role upstream's setup step writes that the adapter does not answer. Fix each in the adapter, `src/pstack/overlay/pstack/docs/harness/moai.md`, never in the carried text. A test cannot judge reworded prose, so read the `vendor/` diff of the sync too.
- Measure the size again. The text is part of the binary and the release stays under 30 MiB (31,457,280 bytes): build release and `ls -l target/release/moai`, and say the number in the commit. The Windows build is larger than Linux's; CI's `size-budget` job measures Linux only, and the Windows number comes from the release workflow's `build` job at tag time.
- Commit the sync (`vendor/`) and the adapter fix as separate commits, so the sync is a pure copy.
- The script is for contributors. It is not in `CHANGELOG.md`; a change a user sees (a new playbook, a new command in the text) is.

## When something breaks

`docs/recovery.md` covers the tracker files: a stuck lock, a conflicted
snapshot, lines an older binary may have dropped, and a release that went out
wrong.
