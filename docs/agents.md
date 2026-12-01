# Working with AI agents

moai is built so that AI agents run the tracker beside a person. There is no
approval gate: an agent creates, moves and closes work without asking, and the
one thing it asks about is picking up work that belongs to someone else — a
[take over](glossary.md#take-over). This page covers what makes that work — the
instructions an agent reads, the skills and hooks planted for Claude Code, Codex
and Antigravity, the supervisor that hands work to idle Claude Code sessions,
and the `--json` surface a session reads its queue from. The commands'
flags are in [the CLI reference](cli.md), and the words in
[the glossary](glossary.md).

## Tell the agent how the tracker works

`moai init` writes a managed block into `AGENTS.md`: the everyday commands, the three
forks an agent meets (create or backlog, defer or done, split into an epic or not), and the
rules it always keeps. Every other command and rule is in the `moai` skill's
`references/commands.md`, which `moai skill install` plants. The block sits between
`<!-- moai:begin … -->` and `<!-- moai:end -->`, and only the block is rewritten — your
own prose around it stays, and the issues and the journal are never touched.

- **Claude reads `CLAUDE.md`, not `AGENTS.md`.** `init` does not copy the block
  there (two copies would drift); put one `@AGENTS.md` line into `CLAUDE.md` and
  both are read. `init` says so when it sees a `CLAUDE.md` without it
- **An agent that reads some other file** takes the same block from
  `moai init --print`, which writes nothing
- **When the tool grows, run `moai init` again.** `moai status` says when the
  block is stale — written by another binary (build again, then `init`) or edited
  by hand (`init` throws that edit away). `moai init --check` answers `current`,
  `stale` or `missing` and writes nothing

### Where the guide goes

The first `moai init` in a terminal asks, and `--guide` says it without asking:

| `--guide` | What `init` writes | When to pick it |
|---|---|---|
| `block` | the guide inside the `AGENTS.md` block | what `init` has always done, and still does when a script or an agent runs it |
| `file` | the guide in `.moai/guide.md`, and a few lines in the block that point at it | `AGENTS.md` is yours and you want it short — the screen's pick for a committed tracker |
| `hook` | nothing in `AGENTS.md`; the hooks tell Claude instead | the tracker is kept out of git — the screen's pick there |
| `none` | nothing (`--no-agents`) | you hand the guide over some other way |

- **`file` keeps one way to the text everywhere.** The link names
  `moai init --print` as well, so a clone that lacks the file still gets the same
  guide from the binary. `--check` and `moai status` measure the link and the file
  both. Linked worktrees read the guide from the main tracker. A clone with no
  tracker uses the `--print` fallback without a false hand-edit notice; once the
  tracker exists, a missing or edited guide reads as stale and `init` writes it again.
  The link ends in a hash of the guide it points at, so a guide another version of
  moai wrote reads as that binary's, not as a hand edit — rebuild before you plant it again
- **`hook` needs the hooks installed**, so `init` installs them with it
  (`moai skill install --scope local`) and refuses `--no-skill` beside it. The
  first prompt of a session then carries the board and one line saying the usage
  is in the `moai` skill. That line appears in any checkout whose `AGENTS.md` has
  no moai block, and only there
- **Nothing records which one you picked.** Run again, `init` reads it from the
  block — a link means `file`, any other moai block means `block`, and that block is
  kept current even in a tracker kept out of git. These checks run on the first
  initialization too, so a clone keeps an existing link. With no block, installed
  moai hooks mean `hook`, and a plain rerun leaves those hooks installed without
  calling the installer again. Otherwise a tracker kept out of git is left without
  a block and a committed one gets the block
- **Switching from `file` to `block` takes the guide file away.** Once `AGENTS.md`
  holds the whole block, `moai init --guide block` removes `.moai/guide.md` and says
  so. A file there that does not open the way the moai guide does is yours: `init`
  leaves it and says that too
- **An `AGENTS.md` that links to a file `init` appends to gets no block.** With
  `AGENTS.md -> .gitattributes` or `-> .gitignore`, planting the block would replace
  the rules `init` just wrote. `init` leaves `AGENTS.md` alone and names it, and
  `--check` names it as well — make `AGENTS.md` a regular file to get the block

## Plant the skills

    moai skill install                     Claude Code, just me (the default)
    moai skill install --scope project     Claude Code, the whole team through the committed settings
    moai skill install --agent codex       Codex: the committed .agents/skills/ and .codex/hooks.json
    moai skill install --agent antigravity Antigravity: the same .agents/skills/ and .agents/hooks.json
    moai skill install --agent auto        whichever of claude, codex and agy is on PATH
    moai skill install --with moai-tmux    plant an optional skill too (--without takes it out)
    moai skill install --with moai-saycode the same, for the Saycode one
    moai skill install --with moai-herdr   the same, for the herdr one
    moai skill status                      what is planted where, and what differs

`--agent` names who the skills are for — `claude` (what you get when it is left
out), `codex`, `antigravity` or `auto` — and can be repeated.

- **Claude Code gets a plugin.** `skill install` writes it into
  `.claude/moai-plugin/` and registers it with `claude`; your `settings.json` is
  `claude`'s to write, and `--scope` picks where it registers. A Claude session
  that is already open keeps the old copy until you reopen it. Claude's hooks
  come with the plugin
  - **Commit the plugin directory except `marketplace.json`.** That file is
    per machine: the marketplace name carries a hash of this checkout's path,
    so a Linux clone and a Windows clone would overwrite each other. The plugin
    writes a `.gitignore` beside it that keeps it out of git, and the plugin's
    version no longer depends on the name. After a clone, `moai skill install`
    writes it again. A repository that committed it with an older moai gets
    one line from `skill install` with the command that stops tracking it:
    `git rm --cached -- .claude/moai-plugin/.claude-plugin/marketplace.json`.
    Once that is committed, every other clone loses the file on its next pull
    (git deletes a file another commit stopped tracking); run `moai skill install`
    there once to write it back. `moai skill status` warns when the planted plugin
    is missing that file; its JSON output carries `market_missing`
- **Codex and Antigravity read the same `.agents/skills/`** in the repository, so
  naming either writes it for both. There is nothing to register — commit the
  directory and the team has the skills. `--scope` does not apply to them, and
  one line says so when you give it without Claude
- **Their hooks are each agent's own file** — `.codex/hooks.json` for Codex,
  `.agents/hooks.json` for Antigravity — so only the agent you name gets one.
  Commit them with the skills. **Codex runs a project's hooks only once a person
  trusts them:** open `/hooks` in a codex session in the repository and trust
  moai's, and again after an install that changed them. A hooks file moai did
  not write — one with your own hooks in it — is left exactly as it is, and one
  line says so: merge moai's into it by hand, or move it aside and install again.
  For Antigravity that includes moai's own group with a handler of yours added to
  it, or turned off (`"enabled": false`)
- **`auto` looks at PATH** for `claude`, `codex` and `agy`, says what it found,
  and plants for Claude when it finds none of them

It is safe to run again: files are only overwritten. The one thing it deletes is
a skill directory an earlier moai planted in the same tree and this one no longer
plants — `skills/moai-work/` (gone in 0.9.0) anywhere, and `skills/moai-supervise/`
in `.agents/skills/` (it is Claude Code's only) — and only while it holds nothing
but the files moai planted there. Their text is not compared, so a `SKILL.md` you
edited goes with it, the way an install overwrites one. A directory with a file of
yours in it is left, and one line names it. `moai skill uninstall` takes Claude's
registration away and leaves the files; with
`--agent codex` or `antigravity` it prints the `rm -r` lines for moai's skills
in `.agents/skills/`, and the `rm` line for that agent's hooks file when moai
wrote it, and deletes nothing. `moai skill status` shows Claude's registration
and names a retired skill's directory left in Claude's tree,
whether `.agents/skills/` holds this version's skills (a CRLF checkout counts as
the same text) and names a retired skill's directory left there, whether each hooks file is
this version's (or not moai's) — judged by the moai that file calls, the way the
plugin is, so a different build running `status` does not ask to plant again —
and whether `codex` and `agy` are on PATH — and exits 0 whatever it finds.

**One text serves every agent.** Both trees get the same `moai` and `moai-wiki`
skills. The steps only one agent has — entering a worktree, asking the person,
calling the review, changing the model, clearing the window, calling a skill,
stopping what a review left running — sit in a "Words per agent" table in the
`moai` skill, one column per agent, and each agent reads its own. A step an agent
does not have reads `—`: tell the person and go on. The supervisor skill, its
tmux, cmux, Saycode and herdr companions and the recovery skill, planted for Claude Code only,
name Claude Code's tools directly.

Five skills are always planted, and four more are yours to choose:

    moai              the tracker itself — what to pick up, issues, plans, backlog items
    moai-wiki         keeps this wiki in step with the work
    moai-supervise    Claude Code only: hands piled-up backlog items to workers, one at a time
    moai-plan         Claude Code only: interviews and drafts plans on the plan model
    moai-recover      Claude Code only: brings back the sessions of the repository that died
    moai-tmux         optional, Claude Code only: the supervisor's hands on the workers' tmux panes
    moai-cmux         optional, Claude Code only: the same on the workers' cmux tabs (cmux 0.65.0 or later)
    moai-saycode      optional, Claude Code only: the supervisor's hands on the workers' Saycode sessions
    moai-herdr        optional, Claude Code only: the same on the workers' herdr panes (herdr 0.8.0 or later)

- **`moai`** is the tracker skill — what an agent reaches for instead of a
  to-do list of its own
- **`moai-plan`** interviews you, sends a draft to the configured planning model and registers the approved plan. It is planted only for Claude Code.
- **`moai-wiki`** is followed by the window that did an epic, to fix the page
  that teaches what the epic changed; a person can also call it to sweep
  everything merged since the last release
- **`moai-supervise`** makes a Claude Code session the
  [supervisor](glossary.md#supervisor), which hands the
  [backlog items](glossary.md#backlog), one at a time, to
  [workers](glossary.md#worker) — subagents it raises on the model each role
  calls for, or the idle sessions of the same repository — and takes their
  reports. It picks, sends and checks; it does not fix and it does not merge.
  It is planted in the Claude plugin only, since it raises Claude Code's
  subagents and talks through Claude Code's own messaging —
  [Hand work to workers](#hand-work-to-workers).
  The worker's way of working is on
  [the workflow page](workflow.md#work-in-a-worktree)
- **`moai-recover`** is what you call when the sessions died together — a
  restart, an OOM kill — to bring them back where they stopped —
  [Bring back sessions that died](#bring-back-sessions-that-died)
- **`moai-tmux`** is what the supervisor loads when it runs inside tmux: it maps
  a worker's `ListAgents` name to its pane and lets the supervisor label, clear
  and paste into that pane, and open new worker panes once you say yes —
  [In tmux](#in-tmux). It is planted only where you choose it
- **`moai-cmux`** is the same for a supervisor running inside a
  [cmux](https://github.com/manaflow-ai/cmux) tab: it maps a worker to its cmux
  surface, labels the tab, clears and pastes, and opens new worker splits once
  you say yes — [In cmux](#in-cmux). It is planted only where you choose it
- **`moai-saycode`** is what the supervisor loads when it runs inside a Saycode
  session: it lists the workers through `happy agent`, sends their work as a
  prompt, clears a reported worker, reads a stalled one, and opens new worker
  sessions once you say yes — [In Saycode](#in-saycode). It is planted only
  where you choose it
- **`moai-herdr`** is the same for a supervisor running inside a
  herdr pane: it maps a worker to its herdr pane, labels
  the pane, clears and pastes, notices a worker that waits on you, and opens new
  worker panes once you say yes — [In herdr](#in-herdr). It is planted only
  where you choose it

### Optional skills

An optional skill is planted only where you ask for it — today that is
`moai-tmux`, for a person who runs the supervisor inside tmux, `moai-cmux`,
for one who runs it inside cmux, `moai-saycode`, for one who runs it inside
a Saycode session, and `moai-herdr`, for one who runs it inside herdr. Each takes
the same lines with its own name.

    moai skill install --with moai-tmux       plant it
    moai skill install --without moai-tmux    take it out again
    moai skill uninstall --only moai-tmux     the same, under the uninstall name
    moai init --with moai-tmux                plant it with the rest on the first init
    moai skill install --with moai-cmux       the cmux one, the same way
    moai skill install --with moai-herdr      the herdr one, the same way

- **Nothing writes the choice down.** A skill planted in the tree is the answer.
  So a plain `moai skill install` refreshes the optional skills already planted
  and plants no new one, and a first install plants none
- **The first `moai init` in a terminal offers a row per optional skill** under
  the hooks and skills row. A row starts checked when the skill is already
  planted, or when your shell says you use it (`$TMUX` set and not cmux's
  `/tmp/cmux-…` stand-in, for `moai-tmux`; `$CMUX_SURFACE_ID` set, for
  `moai-cmux`; `SAYCODE_AGENT_ENV` set, for `moai-saycode`; `HERDR_ENV` set,
  for `moai-herdr`). The herdr row stands last, so the rows before it keep their
  places, and a tmux running inside a herdr pane checks both. Where nothing is
  asked — a script, an agent, `--yes` — only what `--with` names is planted,
  never what the shell suggests — herdr's mark included
- **`uninstall --only` keeps the registration.** It removes that skill's
  directory (only while it holds nothing but moai's files) and brings Claude's
  registration up to the new version where it already stands; where none stands
  it changes the files and registers nothing. A tree moai has not planted
  stays as it is — no plugin, no `.agents/skills/`, no hooks file is made
- **A skill you left out is not drift.** The notice that the planted skills
  differ from this moai's does not count an optional skill you did not plant

## Open a session for each agent

The moai binary never starts a session, and nothing runs headless. Open each one
interactively in the root of the main checkout (inside tmux, cmux or herdr the supervisor may
open more Claude Code panes for you, once you say yes — [In tmux](#in-tmux),
[In cmux](#in-cmux), [In herdr](#in-herdr)), after `moai skill install`
planted that agent's skills and hooks. Each session asks its person before it
acts, the way it always does — none is opened in a mode that skips the asking,
with one exception you are told of before you say yes: a worker session the
supervisor opens through Saycode, which Saycode starts with permission prompts
bypassed ([In Saycode](#in-saycode)).

The root, not a worktree: a session goes into its own worktree under
`.worktrees/` by itself, and that directory sits inside the root, so whatever
the root was given — Codex's trust, Antigravity's workspace — covers it too.

| | Claude Code | Codex | Antigravity |
|---|---|---|---|
| Open it in the root | `claude` | `codex` | `agy` |
| Plant | `moai skill install` | `moai skill install --agent codex` | `moai skill install --agent antigravity` |
| Skills | the plugin in `.claude/moai-plugin/` | `.agents/skills/` | `.agents/skills/` |
| Hooks | in the plugin | `.codex/hooks.json`, trusted once in `/hooks` | `.agents/hooks.json` |
| Supervisor | `/moai-supervise` | none | none |

### Claude Code

    claude

- **Open it the ordinary way**, not with `--dangerously-skip-permissions`
- **A session opened before the install** keeps the hooks it started with —
  older ones, or none — until it is reopened

### Codex

    codex

- **Trust the repository** when Codex asks. It reads a project's own `.codex/`
  only in a folder it trusts
- **Trust moai's hooks in `/hooks`** once, and again after an install that
  changed them. Before the first trust Codex runs none of them, and the five
  rules are words only. Codex keeps that trust per handler, by a hash of each
  one, so after an install that changed some of them the handlers it left alone
  keep running and the changed ones stop until you trust them again — nothing
  says so, and `moai skill status` does not see the trust

**Keep the sandbox where it stands.** Codex runs commands in a sandbox of its
own, and a machine where that works keeps it. `codex sandbox -- true` tells you:
where the sandbox cannot stand — a container whose AppArmor stops bubblewrap
from mounting, say — it fails with `bwrap: Failed to make / slave: Permission
denied`. On such a machine this repository runs Codex without the sandbox,
through a project file that stays out of git:

    # .codex/config.toml
    sandbox_mode = "danger-full-access"

and one line, `/.codex/config.toml`, in `.git/info/exclude`. **Do not commit
it**: anyone who clones the repository and says yes to Codex's trust question
would run with the sandbox off, and the question does not say so.
`.codex/hooks.json` in the same directory is committed — the two part ways
there. Only the sandbox goes: the approval setting is left at Codex's default.

A Codex session can also be a supervisor's worker in a [tmux pane](#in-tmux),
[cmux tab](#in-cmux) or [herdr pane](#in-herdr), with `Worker: codex` in its assignment. The assignment
names `references/worker-codex.md` by its absolute path; Codex reads `worker.md`
beside it, then those differences. Reports are epic notes in the root's tracker
— after unfolding a backlog, Codex first names the new epic on that backlog
with an `Unfolded:` note. The supervisor reads them from the file, so a note
needs no commit of its own; the epic's one tracker commit comes at its close. After tests and commits, Codex writes `Review-ready:`
and stops; the supervisor's review subagent reviews the work before a second
"merge and close" assignment, and Codex then takes the review's fixes in itself.
Record the model that actually ran in the issue's `model:` note, without a token
count. Hook trust in `/hooks` is still required as above.

### Antigravity

    agy

- **Open it the ordinary way**, not with `--dangerously-skip-permissions`. It
  asks its person before a command, like the other two
- **Pick the model as you open it** (`agy --model <model>`). The skills have no
  step for changing it later
- **Its hooks are `.agents/hooks.json`.** Antigravity has no session start and
  no prompt event, so the first model call of a turn stands in for both

## What the hooks do

The hooks catch the same few places in each agent's session. Each calls
`moai hook`, which nobody runs by hand.

| When | What happens |
|---|---|
| The session starts | A baseline of the warnings is written. After a compaction, what the session was holding is loaded back into it |
| A person sends a prompt | The `moai status` board is loaded once per session, under a line saying how much to write |
| Before a tool call | The five rules below are checked |
| The turn ends | If the session still holds work, the turn is held once and asks for a [`Next:` note](glossary.md#next-note) for whoever comes after; it is also held when the [warnings](glossary.md#warning) grew. That question has a fixed room: open reviews tied to the held work, and held rows that would close their epic if deferred, get it first; the other held rows fill what is left from the top, those that do not fit are left out whole, and one more line counts them and names `moai prime`, which lists everything held |

**The hook never fails the session.** Whatever goes wrong inside it, it exits 0,
and the only thing it refuses is the one tool call that broke a rule. A person
typing `moai` in a terminal never passes through it.

**Each agent has its own shapes, the rules are one.** The hooks tell `moai hook`
whose they are (`--dialect`), and what differs is only what goes in and out:

- **Codex** sends hooks only for its shell, `apply_patch` and MCP calls — a
  patch is checked file by file, whether it came through the `apply_patch` tool
  or was typed as `apply_patch <<'EOF'` in the shell, and one file that breaks a
  rule refuses the patch
- **Antigravity** has no prompt event, so the first model call of each turn
  loads the board; it has no session start either, so the baseline is written
  there too. A line the rules only add to a tool call — fork 1's second
  question, say — has nowhere to stand in its answer and is not shown

**Where no hook stands, the rules are words only** — an agent without them,
Codex before the trust in `/hooks`, a tool call that sends none. Nothing is
refused there; the `AGENTS.md` block asks the agent to keep the five itself,
rules 4 and 5 most of all.

## The five rules

A refusal opens with the rule's number and name, and hands over the command that
gets through — run it as given. None of them waits on a person except rule 5.

1. **New issues stay inside what you picked up.** While an agent holds work (its
   [focus](glossary.md#focus)), a `moai add` must land in the same
   [epic](glossary.md#epic) (`-e <epic>`) or under the held issue
   (`--parent <id>`). Something for later goes in as `moai backlog add`, which this
   rule never stops; nor does it stop a whole plan created with `moai add --from`
   or milestone creation, which groups a release rather than creating an issue
2. **Pick something up before you change the repository.** A file edit
   (`Edit`, `Write`, Codex's `apply_patch`, Antigravity's file-writing tools) or
   a shell write (`>`, `>>`, `sed -i`, `tee`, the destination of `cp`, `mv` or
   `install`) to a file in the checkout needs a
   held issue — `moai mv <id> in_progress`, or `moai add` first if it was not in
   the plan. Not counted: `.moai/`, `.claude/`, `.agents/`, `.codex/`,
   `.worktrees/`, `.git/`, `target/`, `node_modules/`, and anything outside the
   repository. A session holding work is refused a write into another epic's
   worktree, even while a held row has no worktree yet. A session whose held work all
   has a worktree standing (`.worktrees/<epic>`) is also refused a write that lands in
   the main checkout — wherever its shell stands, and also when the write comes after a
   pick-up on the same line. The refusal names the same file where its work lives.
   Workers stay in the root and reach their worktree by absolute path, so this is
   what keeps a relative path from landing in the checkout every session shares.
   `git apply`, `patch` and what a script writes are not seen (moai-qrja)
3. **A review is an issue too.** `/code-review` needs an open review issue tied to
   the held work, and that issue needs an angle in its body (`-b`) — what is being
   looked for and why. Moving it to `done` needs a closing line (`-m`) saying what
   was taken in and what was handed on
4. **Never kill the person's tmux server.** `tmux kill-server` or `kill-session`
   without `-L`/`-S`, and `pkill`/`killall` aimed at tmux, are refused even
   outside a tracker. A tmux under test gets its own server:
   `env -u TMUX tmux -L <unique name> …`. Inside `cmux claude-teams` (`$TMUX`
   starts with `/tmp/cmux-`, or cmux has announced the shim in
   `CMUX_CLAUDE_TEAMS_TMUX_SHIM`) the `tmux` on `PATH` is cmux's shim and drops
   `-L`/`-S`, so there its `kill-*`, `new-session`, `new-window`, `split-window`,
   `send-keys` and `respawn-pane` are refused whatever socket the line names. Every rule-4 refusal there hands
   `env -u TMUX <real tmux> -L <unique name> …` on the real tmux's absolute
   path — `type -a tmux` lists the candidates; take one whose `readlink -f` has
   no `cmux` in it (moai-e7vm)
5. **Ask before you pick up someone else's work.** Moving a row assigned to
   someone else, or to nobody, into a started column is refused without `--take`.
   The agent asks the person watching, and on a yes runs
   `moai mv <id> in_progress --from todo --take -m '<who said yes>'` — it becomes
   the assignee and a `Taken-over:` note keeps whose it was (moai-0zjo)

**Who the agent is** comes from `--user "Name (email)"`, then `MOAI_ACTOR`, then
`git config`. When none of them says, a write stops and asks for one — reads
never ask — and rule 5 sets nothing apart.

## Hand work to workers

moai carries no messaging between agents, and the moai binary never launches one.
The supervisor is a Claude Code session, and by default its
[workers](glossary.md#worker) are **subagents** it raises with Claude Code's
`Agent` tool — each on the model its role calls for. When you want to watch the
workers' windows, or the worker is Codex, the workers are **sessions** instead
([In a session](#in-a-session)). Codex and Antigravity have no supervisor skill; a Codex session can still be a
worker in a tab or pane. Sessions working independently pick their own work
with `moai ready`.

### The models are yours

Which model each role runs on is your own choice, kept in your user config under
`[models]` — the file `moai models` names on its last line. These are the
defaults; write only the keys you change:

```toml
[models]
plan    = "fable"
develop = "sonnet"        # development — most work
complex = "opus"          # the write path, concurrency, the storage format, hooks, several files' contract
review  = "opus"          # the epic-end review
docs    = "sonnet"        # a backlog item that only touches the wiki or the CHANGELOG
bulk    = "haiku"         # sorting, summing up, a review text past 64KB, the same mechanical fix
codex   = "gpt-6.1-sol"   # a Codex worker
review_grade   = "xhigh"  # low|medium|high|xhigh|max
review_raise   = "never"  # never|write-path — raise the epic-end review one step
effort         = "medium" # develop, docs, bulk
effort_complex = "high"   # complex
effort_plan    = "xhigh"  # plan
```

`moai models` shows the table with the defaults marked; `moai models --json` is
what the supervisor reads at the start of every round, so a change counts from the
next one. A grade or an effort that is not one of the five words falls back to its
default with one line on stderr, and an unknown key is named and skipped. A
model name is not checked: the Claude roles go to Claude Code's `Agent` as written,
so write a name it raises a subagent on, and the supervisor tells you when one is
refused.

A repository can recommend models too — a `[models]` table in its
`.moai/config.toml`, with the same keys. It overrides the defaults, and your user
config overrides it: the repository recommends, you choose. `moai models` marks a
value that came from there `repo` and names the file on its last line; a bad value
there is named and skipped, and no other command stops on it.

`moai models` marks each line for its own value only. The level lines name the
roles they pair with — `effort` goes with `develop`, `docs` and `bulk`,
`effort_complex` with `complex`, `effort_plan` with `plan`, `review_grade` with `review`. The supervisor passes `effort_plan` to its planning agent.

### How much the agents write

Set the detail in your user config, or inspect the effective value with `moai writing`
or `moai writing --json`:

```toml
[writing]
detail = "brief" # or "detailed" (the default)
```

`detailed` asks for context, decisions, steps and acceptance; `brief` asks for the
essential what, where and next. A repository can recommend a value in its own
`.moai/config.toml`; your user setting wins. The hook's first board names it, and
so does the first board after a compaction (as does the line that carries held work
back, when there is any). The supervisor passes it to workers and planning agents, and
the installed guidance explains it. Nothing checks text length or changes existing text.
Machine-readable lines keep their format in either mode. JSON includes `detail`,
`written`, `repo`, `path` and `repo_path` to identify the effective source.

The planted AGENTS block points agents to markdown guidance in the `moai` and
`moai-wiki` skills; both planning briefs carry the same reminder. The guidance
explains when footnotes, math, diagrams, snippets and pictures help and what
terminal surfaces show. Run `moai init` and `moai skill install` in each project
to refresh the block and skills after an upgrade.

### One round

1. **Make the supervisor — one per repository.** In one Claude Code session in
   the repository's root, call `/moai-supervise`; it asks you first whether
   another window already runs it, and a supervisor that is sent work refuses
   it. It reads `moai models --json`, runs `moai due apply` so a near
   [deadline](glossary.md#deadline) has raised what it calls for, and picks
   backlog items that do not collide with the work open. For each one that
   carries no deadline it asks you when it is due — never required, and with no
   answer it sends none
2. **The `plan` role unfolds it first.** The supervisor raises a subagent on the
   `plan` role's model to split the backlog item into an epic and its issues,
   hang the milestone and the deadline on the epic, and give every member a body
   the worker can start from; it hands back the epic and a difficulty per member.
   The worker is then sent that epic from step 2. Backlog plans and `moai-plan`
   drafts preserve the same decisions, exclusions, contracts and budgets. File
   locations, line numbers and proposed signatures guide navigation; acceptance
   describes failures the tests must catch. Shared files and the overall order
   belong in the epic, with each member pointing to its own place
3. **It picks a role and raises a worker.** Each backlog item goes to one role —
   `develop` or `complex` by one word of difficulty, `docs` for the wiki and the
   CHANGELOG, `bulk` for mechanical work — and the supervisor raises a subagent
   on that role's model and effort. How many run side by side it asks you once a
   round. Raised inside the supervisor's session, the worker stands in the root,
   so it works its worktree by absolute paths. The role is measured on the members
   the `plan` subagent wrote
4. **The prompt carries the assignment and names the steps.** It opens with a
   line naming the work and telling the worker to read the
   [brief](glossary.md#brief) — the worker's numbered steps, a file of the
   supervisor skill (`references/worker.md`) given by its absolute path — and
   from which step to follow it. The review brief a subagent worker hands its
   reviewer stands in that file too. The rare branches (you away, a subdirectory
   project, carrying on stalled work, a review the hook keeps refusing) stand
   beside it in `references/worker-branches.md`, and the milestone branch and
   unfolding a backlog in `references/worker-setup.md`; the worker reads those
   when its assignment takes one. The lines after that fill this assignment — the
   backlog, the model, the effort and the difficulty, whether the worker is a
   subagent or a session, the models and efforts per role it may hand pieces of
   its work to (`Subagents:` — `none` for a Codex worker), the work running alongside, the root branch and the
   base branch, the milestone, the deadline (`Due:`), the root and whether the person is away
5. **The worker does the work in a worktree** — picks the members up (a backlog
   sent to it directly it unfolds first, as the `plan` subagent would), works in
   `<root>/.worktrees/<epic>`, has the epic reviewed, merges, closes, leaves a `Next:` note and, last of all, reports. A
   subagent leaves the report on the epic as a `report:` note first and then
   hands it back — the notice that it ended is the report, and the note is what
   a supervisor that restarted reads. A design question the notes do not settle
   comes back as `decision needed: <id>`; the supervisor asks you and wakes the
   same worker with your answer. Work that reads heavier than the model it was
   raised on comes back, before anything is picked up, as
   `Model: raise to complex`, and the supervisor raises a new worker on that model,
   its message's `Model:` and `Effort:` lines changed to match
6. **The supervisor checks the report** — the merge is on that work's base branch, the
   epic is done, the worktree is gone — writes the
   [model line](glossary.md#model-line) of a subagent worker from the report's
   `Model ran:` and `Subagent ran:` lines, looks for members a session worker
   closed without one — all before it marks the report `Report-checked:`, since a
   supervisor that starts again reads only that mark — unfolds a `member refused:`
   backlog item into its epic, and sends the next backlog item to a new worker

**The epic-end review is the epic's only one, on the review model.** The worker
reviews the whole epic once, at the end, with `/code-review` at `review_grade` —
`xhigh` by default. The grade is raised one step, at most once and never past `max`,
only when `review_raise = "write-path"` and a member touched the write path,
concurrency, the storage format or hooks, or the worktree carries members of two
epics; the default `never` keeps `review_grade` as written. A
subagent worker raises that review as a subagent of its own on the `review`
model, because a review called from a worker runs on the worker's model. It
never starts another agent program. The filled review prompt is saved as
`<scratchpad>/<epic>/brief.md`; the reviewer reads that file before starting and
writes its original findings beside it as `review.md`. Separate epic directories
keep parallel reviewers from overwriting each other's input or results. When rule
3 keeps refusing the review after
the review issue is picked up, the worker reviews the diff by hand in its own
session and opens the review text with `Manual review:`, so the next reader does
not take its sweep for what the review command found.

**When the hook refuses a member the worker needs** (rule 1, a file held beside
it), the worker does not create it under the other epic the refusal offers. It
parks it as a backlog item under its own epic and reports `member refused:`; the
supervisor unfolds it into that epic.

**A repository can keep `.moai` out of git** (`.gitignore`, `.git/info/exclude`).
The supervisor and the worker ask `git -C "<root>" ls-files --error-unmatch --
.moai/issues.jsonl` once; on a non-zero code they skip every tracker commit and
the tracker lives in the root's file alone.

**A root path the shell lines cannot carry stops the round.** Every shell line the
supervisor and the workers build puts the root in double quotes, so a space in it
is fine. A root holding `"`, `$`, a backtick or `\` (a Windows path's separators
aside) is not: the supervisor stops the round, names the path and sends nothing,
and the quoting is yours.

**The hook reads a subagent worker as the supervisor.** A subagent's tool calls
carry the supervisor's session, so the rows it picks up are the supervisor's
[focus](glossary.md#focus) as well, and the hook holds the supervisor's turn end on
them — once a session, as it holds any session's. A row a session picked up
for certain stays its own even when a sibling worktree's name points at it — that
is what keeps rule 1 guarding a subagent in the root and lets its review through
rule 3 once the worker has picked the review issue up (moai-pxui). A pick written
after `&&`, which may not have run, does not count: the name still wins.

**Stalled work** — a member picked up with no live session working it — the
supervisor looks for before any new backlog, and it reads it from the tracker,
not from `ListAgents`. The `stranded` warnings in `moai status --json` name rows
picked up while no live worktree holds them (a row picked up less than an hour
ago does not show), and the `Place` line of `moai show <id>` says where each one
stands. Only Place `none` is handed on to an idle worker; a path and `not
showing yet` are left alone. A place is read from the worktree's name and the
pick-up mark `moai mv` leaves where it was typed — never from a sibling's
snapshot — so a row picked up in the root and carried into a worktree whose
name is not its id shows `none`. `stranded` cannot tell a gone worktree from
work done in the root with no worktree, so while a `busy` session of the
repository stands in `ListAgents` the supervisor asks what it holds before
handing the row on. A worktree that is still there and whose name or mark points
at the row never shows under `stranded`:
its session has not ended because it reads idle — its person may be answering
it — nor because its name is gone, since a worker restarted with
`claude --resume` comes back under a new session name. In both cases the
supervisor waits for the person to say that window has ended. Whether stalled
work is carried on or put down is the person's call.

The hook's **heartbeat** adds a separate `lost_session` signal: a worktree can
still stand after its holding session goes silent. `moai show <id>` gives the
last event, time and resume or takeover commands. The explorer and web pause
that row's spinner and add `!`; the web also tints the row red. This is local
to this machine; no heartbeat means unknown, not lost. A long build or a session
waiting after `Stop` can be silent too. Check it with the person before handing
it on. See [An agent session died](recovery.md#an-agent-session-died) for the
commands and the configurable 30-minute threshold.

**Work inside a milestone has a branch of its own** (moai-nvju). The base
branch the message carries is the root branch for work outside every milestone,
and `milestone/<milestone id>` for work inside a live one — even one that has
not started running yet. That branch is checked out in a long-lived worktree,
`.worktrees/milestone-<milestone id>`, which the worker handed the milestone's
first epic raises from the root branch when it is missing. Each epic branches
from it and merges into it — the worker runs that merge, and the `branch -d`
after it, from the root as `git -C .worktrees/milestone-<milestone id> …` — and
the supervisor checks a report's merge on that branch, not on the root branch.
The root branch takes the milestone branch in once, at the release; until then
a milestone's finished work does not stand on the root branch. Branches go in
with `git merge --no-ff` as they stand, never rebased or squashed.

**When the person steps away**, they tell the supervisor, and its messages say
`Person: away`. The worker then settles a design question by its own
recommendation and leaves `Decided alone: …` on the issue instead of waiting,
and stops at anything that cannot be undone. Nobody makes a deadline up for you:
the message's `Due:` is then the one the backlog item already carries, or `none`.

### In a session

When a person asks an agent to show something in their open explorer or web tab,
the agent can use `moai ctl ls` and `moai ctl state` to find that window, then
change its view or offer a `moai ctl propose` suggestion. The window stays under
the person's control; [Control an open window](ctl.md) explains its verbs,
suggestions, and read-mark rules. Tracker column moves and notes still use
`moai mv` and `moai note`.

A third-party program that needs to read the tracker often can use the local read API instead of running the CLI each time; see [Read the tracker through the daemon](daemon.md).

When you ask to watch the workers' windows, and for a Codex worker, the workers
are sessions. The supervisor talks to them with Claude Code's own tools —
`ListAgents` to see who is here, `SendMessage` to hand over work and to report
back.

- **Open the sessions.** Every Claude Code session a person opened in the
  repository's root on this machine that sits idle in `ListAgents` is a worker —
  a Remote Control or cloud session cannot read the steps file the supervisor
  names. `ListAgents` shows no directory, so the supervisor knows a session of
  this repository by its name, which Claude Code slugs from the directory it was
  opened in (`moa-issue-bc` for `moa-issue`, `tvshop-updater-ca` for
  `tvshop_updater`) — a session you renamed is not counted. A name is only a
  candidate: a session of another repository whose name happens to start the
  same way refuses the work when `Root:` is not its repository. Nothing
  registers it, and nobody is asked which ones
- **The message goes by `SendMessage`** with `notify_when_idle`, and the
  supervisor waits for the report; it does not poll `ListAgents`. The worker
  reports with `SendMessage` too — if that send fails because the supervisor
  restarted, it leaves the report as a `report:` note on the epic, and a
  supervisor that starts or resumes reads those before it waits. Then it tells
  its person whether the window can be cleared now, and ends its turn; the next
  message wakes it
- **A session asks you itself.** It puts a design question to you with its own
  question box, and it asks you to switch its model with `/model` when the work
  reads heavier — a running session's model changes only that way

**Outside tmux, cmux and herdr, clearing a window is the person's.** The context lives
in the tracker, so a worker may be cleared (`/clear`) between tasks — its report
says when that is safe and when it is not. Without tmux, cmux or herdr the supervisor
never types into a window.

**What the messages do not do.** A session in a different permission mode
keeps an incoming message for its person's approval; a subagent's message goes
out under its parent session's address; an `@path` in a message attaches
nothing, so the message names the steps file by its absolute path and the
worker reads it.

### In tmux

When the supervisor runs inside tmux (`$TMUX` is set, and is not cmux's
`/tmp/cmux-…` stand-in — [In cmux](#in-cmux)) and the `moai-tmux`
skill is planted ([optional skills](#optional-skills) — `moai skill install
--with moai-tmux`), it also loads that skill and works on the workers' panes of
your own tmux server (moai-u99i). Without tmux, or without the skill, nothing of
this happens.

- **Which pane is which worker.** Claude Code keeps a record per process under
  `~/.claude/sessions/`; the skill reads the live ones (the pid alive and its
  start time matching) and pairs each `ListAgents` name with its pane `%N`.
  Every tmux call names that pane
- **A label on the pane.** When it sends work, it writes `<worker> <id>` into the
  pane option `@moai`, and removes it once the report is checked. Once a round
  it asks whether you want the labels on the pane borders; on a yes it puts
  `#{@moai}` in front of the running server's `pane-border-format`. Your tmux
  config file is never edited
- **Clearing a reported worker.** After the report is checked, while the worker
  reads idle and its input box is empty, it types `/clear` into that pane before
  sending the next work
- **A message that did not arrive.** When `SendMessage` fails, it pastes the
  message into the worker's empty input box and tells you. A message held for
  your approval is not pasted — it waits for you, and it tells you so
- **A stalled worker.** When a worker goes idle with no report, it reads the
  pane once and tells you what stands there — a permission prompt, a question,
  an error. It never answers in your place
- **No idle worker.** It asks you whether to open new worker panes; on a yes it
  splits a pane running `claude --model <model>` in the root — an ordinary
  interactive session you can see and type into. The pane is opened with
  `remain-on-exit`, so when `claude` exits its last screen stays and tmux
  drops keys and refuses pastes sent there, rather than a shell taking them;
  close a dead pane yourself when you are done reading it

**If anything stands in a worker's input box, or you are scrolling that pane
(copy mode), or the session map no longer reads that pane's session alive, it
does not type** — it tells you. In a pane you opened yourself, a killed Claude
Code leaves its last screen, box and all, above the shell, so the screen alone
is not enough (moai-xpa8.p56).
It never kills a pane, a session or the server, and never runs `claude -p` or a
`--dangerously-*` flag.

- **A session Saycode's daemon started has no pane, and a pane two live
  sessions name is left alone.** Such a session carries in its record the pane
  the daemon was started from, so the skill reads that pane as nobody's and
  types nothing into it. A Saycode session is driven through `moai-saycode`
  instead

**On a Mac** the same works: the session records there carry the process start
time in another form (`ps -o lstart`), and a pane is matched to a session by its
terminal (`#{pane_tty}`), never by reading another process's environment
(moai-p5sz.7q3).

**Codex workers.** The skill finds Codex from the running server's pane
command, path and live process, including a shell launcher's child; it does not
add Codex to the Claude session map. It checks the screen, live PID and completed
report together, leaving copy mode, drafts and dialogs to you. Those checks, the
`/clear` (text and Enter separately) and the paste (`load-buffer`, `paste-buffer -p`
and a separate Enter) run through the skill's `scripts/codex-pane.py ready|clear|send`,
which refuses rather than guesses; you handle any unexpected menu or prompt. The
assignment text comes from `moai supervise message`. New panes require your
yes and use `[models] codex`, read from `moai models --json`; once a round the
supervisor checks official models with `WebSearch` and tells you if that value
is outdated. A `Monitor` runs `moai watch <epic>`, which reads the epic's notes every
two seconds and prints one event with a cursor to rearm from; a backlog sent before its epic exists is watched until
its `Unfolded:` note names the epic. `Review-ready:` goes to the supervisor's
review subagent; the second assignment follows its completed review (moai-uzhx).

**Repository lines in a Codex assignment.** A repository can add its own
instructions to every assignment `moai supervise message` assembles, in
`.moai/config.toml`:

```toml
[supervise]
extra_lines = ["First instruction", "Work on <id> in <root>"]
```

The lines go in order just before `from:`. `<id>` becomes the assigned epic or
backlog ID and `<root>` the repository root; other text is literal. Without the
table the message is unchanged. The setting is the repository's only — your user
config cannot add lines. `supervise message` refuses a key other than
`extra_lines`, a second `extra_lines`, a value that is not an array of
TOML strings, and an entry holding a line break or another control
character; other commands are not affected. The array can span lines, use
literal or basic strings, and include comments and a trailing comma. Upgrade all
moai binaries used for this repository before using a multiline array: v0.49
and earlier reject the configuration for every command. JSON-only escapes such
as `\/` are not valid TOML and are refused; write `/` instead. Under cmux or herdr the supervisor
puts the same lines in the same place, or assembles the message with
`supervise message` (moai-n6fs).

### In cmux

When the supervisor runs inside a [cmux](https://github.com/manaflow-ai/cmux)
tab (`$CMUX_SURFACE_ID` is set, `HERDR_ENV` is not `1`, and `$TMUX` is not set or is cmux's stand-in) and the `moai-cmux` skill is
planted (`moai skill install --with moai-cmux`), it loads that skill and works on
the workers' tabs of your cmux (moai-p5sz). Running tmux inside a cmux tab is
tmux's case — what is typed there goes to tmux; a supervisor started with
`cmux claude-teams` is cmux's case all the same, since that launcher's `$TMUX`
(`/tmp/cmux-…`) is cmux's own stand-in — unless `HERDR_ENV` is `1`, and then it
is herdr's case. **It needs cmux 0.65.0 or
later**: the skill checks `cmux capabilities` once a round, and on an older cmux
it tells you and goes on as if it were not there. Updating restarts cmux and
every session in it, so when to update is yours.

- **Which tab is which worker.** The same records and the same session map; in
  cmux the map asks `cmux top` which surface each live session runs in — a
  worker `cmux claude-teams` started gets its tab too: the tmux its record names
  is the stand-in's answer, not a tmux pane. Every cmux call names that surface
  by its UUID, `--surface <UUID>`. A Claude session under screen, tmux or
  zellij inside the tab gets no surface: typing to the tab could reach a different
  window. The check stops at the cmux app, so a multiplexer outside the app
  does not hide a normal tab (moai-5a28); a session whose ancestors cannot be
  read gets no surface either
- **A label on the tab.** Once a round it asks whether worker tabs should carry
  labels; on a yes it names the tab `<worker> <id>` (`cmux rpc tab.action`,
  action `rename`), and takes the name off once the report is checked (action
  `clear_name`). Claude Code's own title does not overwrite such a name. cmux
  cannot tell a name you gave a tab from Claude Code's title, so the question
  says a label replaces it; tell the supervisor which tab names are yours and
  those tabs get none. A label comes off only while the tab still reads it —
  a name you gave the tab meanwhile stays — and no workspace is renamed
- **Clearing a reported worker.** The same three conditions as in tmux, read
  from cmux's own view of the input box (`surface.input_state`) and from the
  session map, which has to show that worker still alive in that tab — a tab
  whose Claude Code ended can still show its last box; then it sends `/clear`
  and looks once
- **A message that did not arrive.** It pastes the message as one block with
  `cmux paste --submit`, after the same look at the box. cmux also refuses to
  type over someone's words in a Claude Code box its own Claude hook knows;
  that refusal is never forced
- **A stalled worker.** It reads the tab once (`cmux read-screen`) and tells you
  what stands there
- **No idle worker.** On your yes it opens a split beside its own tab running
  `cd "<root>" && claude --model <model>`, without taking focus, and evens the
  splits out. A root holding `!` gets no split — the tab's shell would expand it — so
  it tells you the path. When cmux has no room for another pane it stops and tells you

It never closes a tab, a workspace or a window, never moves focus, and never
passes `--force`.

**Codex workers.** The skill uses `cmux top` and live Codex PIDs whose cwd is
the root or a named worktree, rather than the Claude session map. Before input,
it checks the screen, live PID and completed report together; cmux's input state
alone does not establish an idle, empty Codex composer. It sends `/clear` text,
reads the screen and sends Enter separately; you handle any unexpected menu or prompt.
It pastes a multiline assignment with `cmux paste --surface <UUID> --submit -`
from a file. New tabs require your yes and use `[models] codex`; the supervisor
reads `moai models --json` and checks official models with `WebSearch` once a
round. A `Monitor` runs `moai watch <epic>`, which reads the epic's notes every two
seconds and prints one event with a cursor to rearm from; a backlog sent before its epic exists is watched until
its `Unfolded:` note names the epic. Codex stops at `Review-ready:` for the supervisor's
review subagent and waits for its second assignment. Refused input is never
forced, and drafts and permission prompts remain yours (moai-uzhx).

### In herdr

When the supervisor runs inside a herdr
pane (`HERDR_ENV` is `1` and `$TMUX` is not set or is cmux's `/tmp/cmux-…` stand-in) and the `moai-herdr` skill is
planted ([optional skills](#optional-skills) — `moai skill install --with
moai-herdr`), it loads that skill and works on the workers' panes of your own
herdr (moai-hjy0). A herdr running in a cmux tab, or a supervisor started with `cmux claude-teams` inside
herdr, is herdr's case, since its shell says `HERDR_ENV`; a real tmux running inside a herdr pane is tmux's case —
what is typed there goes to tmux. When several of the skills stand, the order is
Saycode, tmux, herdr, cmux. **It needs herdr 0.8.0 or later**: the skill checks
`herdr --version` once a round, and on an older herdr it tells you and goes on as
if it were not there. A herdr it cannot reach (a socket, a sandbox) is not an old
one: it says what it read and goes on the same way. Updating herdr is yours.

**It also needs herdr's Claude Code integration.** herdr records a pane's Claude
session through that integration, and that is how a pane is matched to a worker.
Where the integration is not installed, a pane carries no session and no worker
can be found; the skill tells you once per round that
`herdr integration install claude` fills it. That command edits
`~/.claude/settings.json`, so running it is yours.

- **Which pane is which worker.** The same records and the same session map;
  herdr then answers which agent stands in which pane (`herdr agent list`), and
  a worker's pane is the one whose session id equals its record's — never by
  title, directory or a name you gave the pane. A session two panes both claim
  has no pane, and nor has a row no pane claims (another terminal, another herdr
  server). Every herdr call that acts on a pane names it by id, since a call that
  names none acts on the pane in front of you
- **A label on the pane.** Once a round it asks whether worker panes should carry
  labels; on a yes it sets the pane's own label (`herdr pane rename`) to
  `<worker> <id>` and takes it off once the report is checked. The label is the
  pane's `label`, not the title Claude Code keeps writing, so it stays through the
  worker's turns until it is taken off. herdr does not say who set a label, so the
  supervisor reads it first: a pane with none gets one, a name you gave the pane
  stays yours, and only a label that reads `<worker> <id>` comes off. No tab,
  workspace or agent is renamed
- **Clearing a reported worker.** The same conditions as in tmux, read from
  herdr: the pane is scrolled to the bottom, herdr reads the agent `claude` and
  `idle` or `done` with the worker's session id, the process in front is
  `claude`, and the input box under the conversation is empty (Claude Code's dim
  placeholder counts as empty), and the session map reads that worker alive in
  that pane. Then it sends `/clear` (`herdr agent prompt`) and looks once
- **A message that did not arrive.** It sends the message as one block
  (`herdr agent prompt`, which pastes and presses Enter once) after the same look
  at the box, and tells you. A message held for your approval is not sent — it
  waits for you. A short turn can already read `done` at the first look, so it
  looks at the screen too before it says the worker took the message
- **A stalled worker.** herdr reads a permission prompt or a question as
  `blocked`. After it sends work and the worker reads `working`, the supervisor
  starts one wait in the background for that worker (`herdr agent wait --until
  blocked`, an hour at most), so a worker that waits on you does not stay
  unnoticed. It reads the pane once and tells you which pane waits on what. It
  never answers in your place, and it does not poll
- **No idle worker.** It asks you once whether to open new worker panes and how
  many. On your yes it splits its own pane — `right` when the pane is at least
  twice as wide as tall in cells, otherwise `down`, read again before each split —
  starting `claude --model <model>` in the root as `herdr agent start worker-<n>
  --kind claude`, without taking focus. The pane is an ordinary interactive
  session you can see and type into. When herdr has no room or a start fails it
  stops and tells you how many opened and which pane stands without Claude Code

It never closes a pane, a tab or a workspace, never stops the herdr server or a
session, never moves focus or resizes, never runs `herdr update`, never installs
or edits herdr's configuration, and never presses a key to answer a prompt for
you. A pane that stands without a worker, or a worker that is done, stays open
until you close it. A worker a pane runs is never headless.

**Codex workers.** The skill finds a Codex worker's pane by its foreground
process: exactly one process whose command is `codex`, standing in the root or a
named worktree. herdr's own `agent` value is only a hint. New panes need your yes
and start `herdr agent start worker-<n> --kind codex -- --model <codex>` with the
`[models] codex` of `moai models --json`. A Codex pane that stops at a trust
question or a prompt is yours to answer. Before it types, it checks the live
process, the screen and the completed report together — herdr's `agent_status`
is not the Codex idle test. It sends `/clear` as text, reads the screen, then
presses Enter on its own. The assignment goes in as one block with `herdr agent
prompt`, and a `Monitor` running `moai watch <epic>` takes the report, as under
cmux. Codex stops at `Review-ready:` for the supervisor's review subagent.

### In Saycode

When the supervisor runs inside a Saycode session (`SAYCODE_AGENT_ENV` is set,
and `happy agent whoami` answers) and the `moai-saycode` skill is planted
([optional skills](#optional-skills) — `moai skill install --with
moai-saycode`), it drives the workers Saycode lists through `happy agent`
(moai-l244). A Saycode session often runs inside tmux, herdr or cmux too; then Saycode
comes first, and `moai-tmux`, `moai-herdr` or `moai-cmux` is only for a worker
Saycode does not list and for the pane labels.

- **Which session is which worker.** `happy agent ls --status` lists the
  sessions standing in the root or a worktree, with their state and what they
  wait on. The Saycode id is the key — a `/clear` changes a worker's
  `ListAgents` name, not its Saycode id. Nothing pairs the two: the session map
  marks a session Saycode started (its record's entrypoint, `remote_mobile`),
  and the supervisor leaves those out of the `ListAgents` workers it counts, so
  no worker is counted twice. A report still comes by `SendMessage`; the
  supervisor ties it to the work by the issue id it carries and the `Sent:`
  note (`saycode <id>`)
- **Sending work.** It starts `happy agent wait … --until turn-end` in the
  background and then sends the assignment with `happy agent prompt` (never
  `--wait`, which reports a failure though the message arrived). The wait ending
  is the notice that the turn ended; the report still comes by `SendMessage`
- **Clearing a reported worker.** After the report is checked, while the worker
  reads `idle` with nothing pending and you have not said you are talking to
  it, it sends `/clear` as a prompt
- **A stalled worker.** A worker in `waiting-input` — a question, a plan
  approval, a permission request — is named to you with what it waits for. It
  never answers in your place
- **No idle worker.** It asks you whether to open new worker sessions, and says
  each one runs with permission prompts bypassed (Saycode starts it with
  `--dangerously-skip-permissions`) and uses your spawn budget. The agent, model
  and effort are yours — a Codex or Gemini worker too — checked against what
  Saycode offers; nothing you left out is filled in. It opens them in the root,
  without Saycode's own worktree, and they show in Saycode's session list

It never `steer`s or `stop`s a worker unless you ask, and never prompts a
session that is still responding or waiting on you.

### Bring back sessions that died

`moai status`'s `lost_session` warning and `moai show <id>`'s Session line
use the local heartbeat to point out silent holders, including a session whose
worktree is still there. Follow [the recovery guide](recovery.md#an-agent-session-died)
for an individual Claude, Codex or Antigravity conversation; the skill below
recovers Claude sessions together.

When the supervisor and its workers died together — the machine restarted, the
container was OOM-killed — open one Claude Code session in the root and ask it
to bring them back ("recover the sessions", "되살려"). It loads `moai-recover`
(moai-uqf7); your asking is the yes.

- **Which died.** It reads the same records under `~/.claude/sessions/` and
  takes the dead ones standing in the root or a worktree, leaving out any that
  is already back, any that another window resumed and then cleared with
  `/clear` or its aliases `/new` and `/reset`, any left for another conversation
  with `/resume` or `/continue` (`~/.claude/history.jsonl` logs each under the id
  it left behind), and older crashes you did not name. Below its table it names
  what it left out with the session id and `cwd`, plus the command and UTC time
  when a conversation was left. You can name one to bring it back: a cancelled
  `/resume` picker, or a deliberate resume that died before writing a line, can
  look left too. When several stand in one directory it asks you once which to
  bring back
- **What each was doing.** From each session's transcript under
  `~/.claude/projects/` it reads its role (supervisor or worker), the issue it
  held and what it was waiting for, adds the uncommitted files and the issue's
  `Next:` note, and shows you one table
- **What died with it.** A background subagent or command that never reported
  back, and a `target` link whose `/tmp/cargo-target/<name>` was wiped — it
  makes that directory again; the build output is gone, so the session rebuilds
- **Bringing them back, workers first and the supervisor last.** Inside tmux it
  splits a pane per session running `claude --resume <id>` (with
  `remain-on-exit`, as above) and pastes a short note on what happened once
  the input box is empty; the supervisor is told its
  workers' names may have changed. Inside cmux (0.65.0 or later) it does the
  same with a split tab per session, and when cmux has no room for another pane
  the sessions left get the lines to type. Inside herdr (0.8.0 or later) it
  splits its own pane per session, starts `claude --resume <id>` in it
  (`herdr agent start`), and pastes the note once the box is empty; if a start
  fails it looks once at that pane, since Claude Code may still be coming up
  there, and the sessions left get the lines to type. Outside all three it prints, per session,
  `cd "<dir>" && claude --resume <id>` and the note to paste. A `<dir>` holding `!`
  gets neither a tab nor that line: it names the path and the id for you to quote

A session Saycode ran is not resumed in a pane — that would run its
conversation outside Saycode. It tells such a session from its transcript,
finds its id as an `ended` row in `happy agent ls --status` and prints
`happy resume <saycode id>` for you to run in a terminal of your own, or you
reopen it from Saycode's session list. A worker that is one comes back before
the supervisor does.

Codex sessions are not in this map and are not resumed by `moai-recover`;
open a Codex session yourself and read its epic notes to continue (moai-uzhx).

It changes nothing in the sessions' work — no commit, no build, no `moai` write.

## Work the queue from a session

Every command takes `--json`. Three are enough for a session to take its next row:

- `moai ready --json` — `ready` is yours to pick up, `others` is ready work that
  belongs to someone else or nobody (ask first), `held` is what is deferred or
  blocked and where to pick it up again
- `moai mv <id> in_progress --from todo` — picks up one id only if it still
  stands where you saw it. A session that lost the race gets `stale` and a
  non-zero exit, and moves on to the next row. Pass one id per call
- `moai prime` — what this session holds and what is next, short enough to load
  into a prompt

A program that draws the tracker rather than works it — a web panel, a dashboard —
reads the settings, the explorer's directories and the inherited values described in
[Draw the tracker from another program](json.md).

The moai binary never launches a session or runs one headless. A person opens
each one — or, inside tmux, cmux or herdr, says yes to the supervisor opening one — and the
session reads these the way that person would.

**Name the AI that did the work** before closing an issue — one note, the
[model line](glossary.md#model-line), one line per issue, read back as `work` in
`--json` and counted by `moai stats`:

    moai note <id> 'model: anthropic/opus-5.5 (high — the write path)'

The model is its real name, not the `/model` alias. The line carries no token
count: what a window or an agent shows is not what the work cost. A subagent
worker's line is written by the supervisor.

## When it goes wrong

- **A tool call was refused.** Read the first line — `Rule N — …` — and run the
  command the refusal hands over. Do not stop to ask a person unless it is rule 5
- **The rules do not seem to stand.** `moai skill status` says whether the plugin
  is registered and whether the binary the hook calls still runs. A session opened
  before the install keeps the old hook until it is reopened
- **A Claude Code session opened in a linked worktree has no moai hooks.** Run
  `moai skill status` from that worktree. The default `local` install belongs to
  one checkout; `git worktree add` does not bring its uncommitted
  `.claude/settings.local.json` along. Open the session in the main checkout
  and aim commands at the worktree by absolute path, or copy the main checkout's
  `.claude/settings.local.json` into the worktree's `.claude/` directory and
  reopen the session there. For a shared installation, use
  `moai skill install --scope project`; its `.claude/settings.json` is tracked
  by git and contains checkout-specific absolute paths that do not work on
  another machine
- **Codex runs none of moai's hooks.** Codex has not been told to trust them —
  open `/hooks` in a codex session in the repository and trust them. An install
  that changed them asks for that trust again
- **`moai status` says the planted skills or hooks differ from this moai's.**
  An older moai planted them — most often after upgrading. Run the line the
  notice names (`moai skill install`, with `--agent codex` or `antigravity`
  where those trees stand); it also removes what this moai no longer plants.
  A successful human-facing `moai update` reminds you to refresh each project
  with that command and `moai init`; it does not refresh them itself
- **`skill install` says a hooks file is not moai's.** It holds hooks someone
  else wrote, and moai will not overwrite them. Merge moai's entries into it by
  hand, or move it aside and install again
- **`skill install` printed two `claude plugin` lines and failed.** The
  registration did not go through — most often `claude` is not on `PATH`; run
  those lines where it is
- **`skill install` refused a path that "points at … outside", "is not a
  regular file" or "is not a directory".** A file or directory under
  `.claude/moai-plugin/`, `.agents/skills/` or a hooks file is a link that leaves
  the checkout (or lands in `.git`), a FIFO or device stands where a file goes,
  or a file or a dangling link stands where a directory has to be made (a
  `.codex` that is a file, say). moai checks every place before the first write,
  so nothing was written — not the other agents' files either — and `claude` was
  not asked to register. `--dry-run` stops with the same line. Replace the link
  with a real file or directory, or move aside what stands there, and install
  again
- **`init` or `skill install` refused a path that points into `.moai`.** A
  committed link (`AGENTS.md -> .moai/issues.jsonl`, a `SKILL.md`, a hooks file,
  or a directory such as `.agents -> .moai`) would land the write in the
  tracker. Nothing is written there and the link stays; `init` exits 0, `skill
  install` non-zero. Replace the link with a real file — see [Recovery](recovery.md#a-write-was-refused-because-a-link-leads-into-moai)
- **`skill install` said it did not read `.claude/settings.json`.** That
  committed file is a link out of the checkout, a FIFO, or unreadable, so the
  marketplaces an earlier moai declared there were not removed. Delete the
  marketplaces the line names from `extraKnownMarketplaces` yourself — in the
  file it links to, when it is a link
- **The board says the `AGENTS.md` block differs.** Another binary wrote it, or a
  person edited it. Build the moai you mean to run and call `moai init`
- **The agent keeps writing into a worktree's `.moai/`.** It does not need to: a
  `moai` run inside a linked worktree writes the main checkout's tracker by itself.
  See [the workflow page](workflow.md)
- **The supervisor finds no worker.** It counts only Claude Code sessions of
  this repository that read idle in `ListAgents` — by name: a session opened
  outside the root, or renamed, does not start with the repository's directory
  name. A session busy on its person's
  work is not one, nor is a Remote Control or cloud session, and Codex and
  Antigravity sessions never show there
- **A worker never answers.** Its session may run in another permission mode,
  where an incoming message waits for its person's approval — look at that
  window

Decided in: moai-2w0s moai-hxma moai-0zjo moai-nqdc moai-bl3x moai-gelm moai-tllo moai-mdzx moai-xs2h moai-h8tn moai-snyk moai-u5wr moai-b6cw moai-ew4o moai-dhxm moai-ml0d moai-nas5 moai-kxkw moai-dj4j moai-54yc moai-bkn4 moai-084j moai-keka moai-zynt moai-j9nf moai-jtvp moai-obxm moai-six5 moai-iu73 moai-r0x8 moai-u99i moai-uqf7 moai-p5sz moai-xpa8 moai-9tqo moai-pxui moai-uzhx moai-wk7i moai-jdwk moai-1m21 moai-d1zn moai-xvvr moai-ns7a moai-zgc1 moai-4v3h moai-i26i moai-p9dh moai-5w6i moai-w0zr moai-8rf1 moai-1f3p

## Archive storage

`moai archive --dry-run` previews closed bundles and `moai archive` moves them
into `.moai/archive/<year>.jsonl`. It is an explicit maintenance command: normal
writes keep using the active snapshot. Milestones stay live. Statistics, search,
`show <id>`, `show --archived` and the explorer can read archive files too.

Reopening with `moai mv <id> todo --from done` restores only the selected row.
Its former bundle remains archived. `moai defer <id> --undo` on an archived row
brings it back the same way — a member reopened under an archived deferred epic
stays out of the plan until that epic is undone, and `mv` names it (moai-b6w3).
Archived IDs stay reserved, and `status`
reports IDs duplicated across storage files. `init` installs the archive merge
attributes alongside the active snapshot's rule (moai-fx9t).
