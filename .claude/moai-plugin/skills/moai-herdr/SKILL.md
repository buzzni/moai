---
name: moai-herdr
description: Use in Claude Code together with moai-supervise when the supervisor runs inside herdr (HERDR_ENV is 1 and $TMUX is not set) — to find the pane in herdr that a worker stands in, from its ListAgents session and to tell whether that pane's input box is one the person left empty. Triggers on "herdr", "worker pane", "worker's pane", "일꾼 칸", "일꾼 창".
---

# moai-herdr — the supervisor's eyes on the workers' herdr panes

This is the supervisor's (`moai-supervise`) companion **when it runs inside herdr** —
`HERDR_ENV` is `1` in its shell and `$TMUX` is not set. Inside a real tmux — one running in a
herdr's panes included — what you type goes to tmux: that is `moai-tmux`, and none of this applies.
Outside both herdr and tmux none of this applies either: the supervisor works through messages
and the person alone. The herdr here is **the person's own**: every workspace and tab they have
lives in it, and every pane you read is one they may be looking at.

herdr's words: a workspace holds tabs, a tab holds panes, and a pane is one terminal. A pane id
reads `<workspace>:p<n>` (`wQ:p3`); your own is `$HERDR_PANE_ID`. A herdr command that names no
pane acts on the pane the person has in front of them — so every command here names its pane.

**This skill does not type.** It finds each worker's pane and says whether its input box is one
that could be typed into. What to do with that — send, clear, open — is not in this skill yet:
tell the person what you found.

## First, the version

This needs herdr 0.8.0 or later. Look once, at the start of the round:

    herdr --version
    herdr pane current --current

If the version is older than 0.8.0, tell the person once that `moai-herdr` needs herdr 0.8.0 or
later, and go on as if this skill were not here. Updating herdr is theirs. If either line prints an
error instead — a socket it cannot reach, a sandbox — that says nothing about the version: tell the
person what it said, and go on as if this skill were not here.

## What never happens

- **No headless run.** A worker you read is an ordinary interactive `claude` the person can see
  and type into. Never `claude -p`, never a `--dangerously-*` flag, never `--permission-mode`
- **Nothing is closed or stopped.** Never `pane close`, `tab close` or `workspace close`, never
  `server stop`, never `session stop` or `session delete`, never `herdr update`. A worker that is
  done stays open; closing it is the person's
- **The person's screen stays theirs.** No `focus`, no `--focus`, no `move`, `swap`, `zoom` or
  `resize`. A bare `herdr` starts the TUI: it is never run here
- **The person's settings stay theirs.** No `herdr integration install` or `uninstall`, no
  `herdr config`, no `server reload-config`, no `channel`. A pane with no `agent_session` below
  means herdr's Claude integration is not installed on this machine: tell the person once per round
  that `herdr integration install claude` fills it — it edits `~/.claude/settings.json`, so
  installing is theirs
- **Never over the person's words.** If a worker's input box holds anything, it is not yours
- **Never in their place.** A permission prompt or a question in a worker's pane is the person's to
  answer — you read it and tell them; you press no key, `send-keys` included
- **No polling of screens or sessions.** Every look below is one look. A second one comes after
  your next step, as its own call — never a loop, never a `sleep`
- **Only a worker's pane.** Never your own pane (`$HERDR_PANE_ID`), and never a pane of another
  repository

## Which pane is which worker

`ListAgents` names a session; herdr needs a pane. Claude Code keeps one record per process under
`~/.claude/sessions/`, and the lines below print one row per record, tab-separated:

    state  name  pane  status  cwd  sessionId  saycode

Read `../moai-supervise/references/session-map.md` and run its session map.

- **Read only `alive` rows.** A `dead` row is a record a process left behind
- `name` is the `ListAgents` name, `cwd` is where the session stands, `sessionId` is the key.
  **Ignore the `pane` column** — it is for tmux and cmux, and the id of a pane in herdr never stands in it
- `cwd` is where the session stands: the root, or one of the worktrees `git worktree list` names —
  wherever they stand. A row standing elsewhere is not a worker of this repository, whatever its name
- **No row at all, and a line saying no record reads alive:** this shell cannot tell live from
  dead — act on no row, and tell the person what it said

herdr answers which agent stands in which pane. One read, no pane to name — it is a list:

    herdr agent list

It prints JSON: `result.agents[]`, one per pane herdr watches, in **every** workspace of that
server. Each has `pane_id`, `agent`, `agent_status`, `agent_session.value` and `cwd`. With
`jq`, one line each:

    herdr agent list | jq -r '.result.agents[] | [.pane_id, .agent, .agent_status, (.agent_session.value // "-"), .cwd] | @tsv'

Join the two on the id, and on nothing else:

- **A row's pane is the `pane_id` whose `agent_session.value` equals that row's `sessionId`.**
  Never by title, by `cwd`, or by a name herdr or the person gave the pane — a title is whatever
  Claude Code last wrote, and two workers can stand in one directory
- **A `sessionId` that two panes both claim has no pane** — neither is yours to read
- **A pane with no `agent_session` has no pair.** herdr's Claude integration fills it
  (see "What never happens"), and without it a worker's pane cannot be found; the worker has no
  pane for this skill
- **A row no pane claims is not in herdr** — another terminal, or a server other than this herdr's: this
  skill has nothing for that worker
- The row whose pane is `$HERDR_PANE_ID` is your own

`agent` should read `claude` for a worker pane; a pane whose `agent` is another program is not a
worker of this skill. `agent_status` is herdr's own word for the pane's state — it has to agree with
`ListAgents` where a step of the supervisor asks for `idle`, and it is **not** the answer to the
next section.

Run it when a step needs a pane, and once more just before you judge a box — a reading from earlier
in the round may be a worker that has died or moved since.

## Is the input box empty

    herdr pane get <pane>
    herdr agent get <pane>
    herdr pane process-info --pane <pane>
    herdr pane read <pane> --source visible --format ansi --lines 20

The box is **empty** only when all four hold, and the session map, run again just before, still
reads that session `alive` and still pairs it with that same pane:

1. `pane get` — `scroll.offset_from_bottom` is `0`. A pane the person has scrolled up to read
   is theirs: do not type
2. `agent get` — `agent` is `claude`, `agent_status` is `idle` or `done`, and
   `agent_session.value` is that row's `sessionId`. `done` is a pane the person has not looked
   at yet; it takes input like `idle`. `working` is a turn in progress and `blocked` is a
   permission prompt or a question — both are the person's. `unknown` is not proof that the
   session ended, and not a box either. An error, or an answer with no `agent_status`, is no
   answer: do not type
3. `process-info` — the foreground process (`foreground_processes[0].name`, or the first word of
   its `argv`) is `claude`. A shell there means Claude Code ended: the screen above it is its last
   frame, box and all, and keys would run in that shell
4. `pane read` — Claude Code's input box is what stands under the conversation between two `─`
   rules, and it starts with the `❯` line. **Empty** is `❯` followed by nothing, or by Claude Code's
   dim placeholder, with every other line between the two rules blank — a draft can begin on the
   line under `❯`. The placeholder is drawn dim (SGR `2`) where the person's text is not; a
   grey you cannot tell from dim is not a placeholder. Anything else — a word, a pasted block, a half-typed command — is the
   person's, and if you cannot tell the placeholder from their draft, it is theirs. A pane with no
   `❯` box at all (a shell prompt, a dialog) is not a box either

If the map no longer reads that session `alive` in that pane, or pairs it with another pane, do
not type: tell the person which pane holds what.

**Then do not type. Tell the person which pane holds what.** Even when all of it holds, this skill
types nothing: it is the answer to "could it be typed into", and the person hears it.
