---
name: moai-herdr
description: Use in Claude Code together with moai-supervise when the supervisor runs inside herdr (HERDR_ENV is 1 and $TMUX is not set or is the /tmp/cmux- stand-in that cmux claude-teams sets) — to find the pane in herdr that a worker stands in from its ListAgents session, to tell whether that pane's input box is one the person left empty, to label a worker's pane, to clear its window and to put a message into it that SendMessage could not deliver, to notice a worker that waits on the person (a permission prompt, a question) and say which pane waits on what, to open new worker panes once the person says yes, and to run a Codex worker in a pane of herdr's (find, open, clear, paste the assignment). Triggers on "herdr", "worker pane", "worker's pane", "open a worker", "label the pane", "clear the worker", "worker stalls", "Codex worker", "일꾼 칸", "일꾼 창", "일꾼 칸 열어".
---

# moai-herdr — the supervisor's eyes on the workers' herdr panes

This is the supervisor's (`moai-supervise`) companion **when it runs inside herdr** —
`HERDR_ENV` is `1` in its shell and `$TMUX` is not set or is cmux's stand-in. A `$TMUX` that
starts with `/tmp/cmux-` counts as not set: it is cmux's own stand-in, which `cmux claude-teams`
sets for Claude Code's agent teams, so a herdr run in a cmux tab or a `cmux claude-teams`
supervisor inside herdr is yours. Inside a real tmux — any other `$TMUX`, one running in a
herdr's panes included — what you type goes to tmux: that is `moai-tmux`, and none of this applies.
Outside both herdr and tmux none of this applies either: the supervisor works through messages
and the person alone. The herdr here is **the person's own**: every workspace and tab they have
lives in it, and every pane you read is one they may be looking at.

herdr's words: a workspace holds tabs, a tab holds panes, and a pane is one terminal. A pane id
reads `<workspace>:p<n>` (`wQ:p3`); your own is `$HERDR_PANE_ID`. A herdr command that names no
pane acts on the pane the person has in front of them — so every command here names its pane.

**This skill types into a worker's pane in two places only** — "Clear a worker's window" and "When a
message does not arrive" — and writes onto a pane's label in one ("Label the pane"). It finds each
worker's pane, says whether its input box is one that could be typed into, and opens new worker panes
once the person says yes ("No idle worker left"). A worker that stalls is read, never typed to ("When a
worker stalls"). A Codex worker's pane takes the same two kinds of typing ("Codex workers"). Everywhere else, and for any pane that fails the empty-box check, tell the person what
you found.

## First, the version

This needs herdr 0.8.0 or later. Look once, at the start of the round:

    herdr --version
    herdr pane current --current

If the version is older than 0.8.0, tell the person once that `moai-herdr` needs herdr 0.8.0 or
later, and go on as if this skill were not here. Updating herdr is theirs. If either line prints an
error instead — a socket it cannot reach, a sandbox — that says nothing about the version: tell the
person what it said, and go on as if this skill were not here.

## What never happens

- **No headless run.** A worker you read is an ordinary interactive `claude` (or, in "Codex
  workers", `codex --model <codex>`) the person can see and type into. Never `claude -p`, never a
  `--dangerously-*` flag, never `--permission-mode`
- **Nothing is closed or stopped.** Never `pane close`, `tab close` or `workspace close`, never
  `server stop`, never `session stop` or `session delete`, never `herdr update`. A worker that is
  done stays open, and so does a pane you opened; closing either is the person's
- **The person's screen stays theirs.** No `focus`, no `--focus`, no `move`, `swap`, `zoom` or
  `resize`. A bare `herdr` starts the TUI: it is never run here
- **Names stay theirs, but two.** The only names you write are a pane's `label` ("Label the pane") and the
  `worker-<n>` of an agent you start ("No idle worker left"). Never
  `tab rename`, `workspace rename` or `agent rename` — the tabs, workspaces and agents are named by the
  person, or by herdr
- **The person's settings stay theirs.** No `herdr integration install` or `uninstall`, no
  `herdr config`, no `server reload-config`, no `channel`. A pane with no `agent_session` below
  means herdr's Claude integration is not installed on this machine: tell the person once per round
  that `herdr integration install claude` fills it — it edits `~/.claude/settings.json`, so
  installing is theirs
- **Never over the person's words.** If a worker's input box holds anything, it is not yours
- **Never in their place.** A permission prompt or a question in a worker's pane is the person's to
  answer — you read it and tell them; you press no key to answer it, `send-keys` included. The one Enter
  of "Clear the Codex window" only submits the `/clear` you typed
- **No polling of screens or sessions.** Every look below is one look. A second one comes after
  your next step, as its own call — never a loop, never a `sleep`. The background wait of "When a
  worker stalls", one per worker, is a single call that herdr itself holds open, not a poll
- **Only a worker's pane.** Never your own pane (`$HERDR_PANE_ID`), and never a pane of another
  repository. Your own pane is named in one place, to read its layout and split it in "No idle
  worker left"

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
Claude worker of this skill (a Codex worker is found by "Codex workers", not by this value). `agent_status` is herdr's own word for the pane's state — it has to agree with
`ListAgents` where a step of the supervisor asks for `idle`, and it is **not** the answer to the
next section.

Run it when a step needs a pane, and once more just before you type into one — a reading from earlier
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

**Then do not type. Tell the person which pane holds what.** — that is the rule for a pane where one
of the four fails. A pane where all four hold is one that could be typed into: only such a pane takes
`agent prompt`, in "Clear a worker's window" and "When a message does not arrive" and nowhere else —
a Codex pane has its own checks, in "Codex workers".

## Label the pane

When you send work (the supervisor's 3), you may write the worker and the work onto its pane's
label — herdr draws it on the pane's border. **Ask the person once per round** whether worker panes
should carry labels: a label is what they read on the pane where they look. On a yes:

    herdr pane rename <pane> '<worker> <id>'

`<worker>` is the worker's `ListAgents` name and `<id>` the backlog or epic you sent. The label is
not the title Claude Code keeps writing (`terminal_title`) — it stays through the worker's turns
until it is taken off. Take it off when that work's report is checked (the supervisor's 5) —
before you clear its window, since a pane that lost its pair can no longer be read — or at once
when the send failed and nothing was delivered, or the worker refused the work:

    herdr pane rename <pane> --clear

**A label the person gave stays theirs.** herdr does not say who set `label`, so read it before you
set one, and again before you take one off:

    herdr pane get <pane> | jq -r '.result.pane.label // empty'

A `pane get` that fails prints an error and no JSON, so `jq` prints nothing too — that is no answer:
set no label and take none off. Set it only when `pane get` answered and that prints nothing — `label` is absent from a pane that has
none — or when it reads `<worker> <id>` of this pane's worker, a label of an earlier send, which you
replace. Take it off only
while it still reads a label: `<worker> <id>`, that pane's worker and a backlog or epic id, yours or
one a supervisor before you left. Any other label is a name someone gave the pane, and `--clear`
would erase it. A pane that carries a name the person gave gets no label. Rename no tab and no
workspace: the names in their sidebar are theirs.

## Clear a worker's window

Before you send a worker its next work, you may clear its window (`/clear`) yourself. Its report
is checked (the first condition below), and if you labelled that pane ("Label the pane") the label
comes off then — **take the label off first**, before you read anything below: a pane that loses its
pair after the clear can no longer be reached, and the label would stay on its border. Then all of these:

1. **Its report is checked** — the supervisor's 5 held all three checks and the
   `Report-checked:` note is written
2. **It reads `idle`** — in `ListAgents` and in its row of the session map
3. **Its input box is empty** (above), read just before the next line, after the label is off

Then, once, to that pane:

    herdr agent prompt <pane> /clear

That types `/clear` and presses Enter in one call. Do not add `--wait`: it holds your call open for
the worker's whole turn. Then, as a separate call,
look once: the session map, run again, reads `idle` for that process and `alive` under a **new**
`sessionId`, and the screen is cleared — the conversation gone, an empty box:

    herdr pane read <pane> --source visible --format ansi --lines 20
    herdr agent get <pane>

`agent get` must show that same new value in `agent_session.value` — that is how the pane is found
again. Then send with `SendMessage` as the supervisor's 3 says. **If any condition fails, herdr
refuses, or the screen does not show it cleared, do not type again** — do what the supervisor's 5
says without herdr: ask the person, or send to another idle worker. When it was the screen that
failed, tell the person that `/clear` may stand typed in that pane's box: pressed later, it would
erase the next message sent there. When the screen is cleared and the map shows the new `sessionId`
but `agent get` still shows the old one, or none, the clear worked and only herdr has not caught up:
look once more after your next step, as its own call, and send once `agent get` shows the new value.
If it still does not, herdr's Claude integration did not tell herdr: that worker's pane is
lost to this skill from here on. Say so, and reach that worker with `SendMessage` alone.

## When a message does not arrive

When `SendMessage` to a worker fails — an error, no such session — and that worker has a pane whose
input box is empty (above, read just before), you may put the message into the box yourself. **A message held for the
person's approval is not one that failed:** that hold is the person's gate, like a permission
prompt, and the held message still arrives once they approve it — pasting it too skips their gate
and hands the worker the same work twice. Tell the person it waits for them instead.

1. Write the message to a file in your scratchpad, and end it with a line naming you — a pasted
   message carries no sender, and the worker reports to the message's `from`. The first line stays
   the message's own, which names the work and the step to start from. The `from:` line is the
   **last** line, because the worker reads the sender from its last line:
   `from: <your ListAgents name>`
2. Read the box once more (above) — the file took a call, and the person may have started typing in
   it since — and only if it is still empty, submit it:

       herdr agent prompt <pane> "$(cat <file>)"

   The whole text is one argument, and herdr pastes it into the box as one message and presses
   Enter once, so the lines of a multi-line message do not each submit. **Put no `--` before it**
   (0.8.0 reads `--` as an unknown option) — a text that begins with `-` goes in as it is — and
   **do not add `--wait`**: it holds your call open until the pane reads idle, done or blocked — the
   worker's whole turn. The text is an argument, at most 128 KiB on Linux; a message of the supervisor's
   is a few KB. If herdr refuses or errors, do not try again — tell the person what herdr said, and
   still look once (3): the text may stand in the box
3. As a separate call, look once: `herdr agent get <pane>` reads `working` — the worker took it.
   `blocked` is a worker that took it and waits on the person (a permission prompt, say): it went
   in, so do not send it again. A turn short enough to be over already reads `done` or `idle`, and
   those words are also the state from before herdr noticed the work — look once more after your
   next step. Either way the message then stands in the conversation and not in the box:

       herdr pane read <pane> --source visible --format ansi --lines 30

   Read it as the empty-box check does: Claude Code's dim placeholder after `❯` is not text left
   unsent. If neither shows, that is not proof the message did not go in, and not a reason to send again:
   tell the person that the message may stand in that pane's box unsent
4. **Tell the person** you did, and into which pane

The worker still answers with `SendMessage`, to the last `from:` line. A worker that answered your
message by refusing the work is not a delivery that failed — it comes out of the candidates (the
supervisor's 2).

## When a worker stalls

`notify_when_idle` tells you a turn ended. A worker that waits at a permission prompt or a question
has not ended its turn, so no notice comes and you would wait for a report that cannot arrive. herdr
sees that state: `agent_status` reads `blocked` when herdr recognised a permission or question UI.

**Look once** when a `notify_when_idle` notice comes with no report, when the background wait below
ends, or when the person asks about a worker that has read `working` far longer than its work should
take:

    herdr agent get <pane>
    herdr pane read <pane> --source visible --lines 40

`agent get` gives `agent_status` and `agent_session`; `unknown` is not proof the worker ended. The
screen says why it stopped — a permission prompt, a question (`AskUserQuestion`), an API or
rate-limit error, or a process that ended (a shell prompt where the box was, or under its last box). **Tell the person**
which pane it is (its id and the worker's name) and what it waits on — "pane `wQ:p3`, worker-1 waits
for a Bash permission". Do not answer the prompt, do not press a key, and do not look again in a
loop. A process that ended is a dead session: bringing it back is `moai-recover`, once the person
asks for it.

**One wait in the background per worker you sent work to.** Once the work is sent — by `SendMessage`
or by "When a message does not arrive" — look once as its own call with `herdr agent get <pane>`.
A look right after the send can still read the state from before herdr noticed the work (`idle` or
`done`): look once more after your next step, as its own call. If it reads `blocked`, the worker
already waits on the person: look once as above and tell the person; start no wait. Only when it
reads `working`, start this with the Bash tool's `run_in_background` and a Bash `timeout`
of 3660000 (Bash ends a background command after 30 minutes unless told otherwise):

    herdr agent wait <pane> --until blocked --timeout 3600000

`--timeout` is always there: without it the wait never ends. It returns when the pane reads
`blocked`, then look once, as above. When it ends because the hour ran out, look once, and start it
again only if that worker still reads `working`. If it errors — the pane is gone — look once and tell
the person.

**A `blocked` return ends that wait, and the person's answer does not start another.** Once they say
they answered — a second prompt in the same work must be noticed too — look once and, only if the pane
then reads `working`, start the wait again with the same line. It is still one wait per worker, started
only after the earlier one ended, and never a loop: a pane that still reads `blocked` is theirs, and
you wait for them to say so.

- **Only `--until blocked`.** A turn that ended (`idle`, `done`) is already `notify_when_idle`'s
- **Never on a pane that reads `idle`, `done` or `blocked`** — that is why you look first. A wait on
  one that already reads `blocked` would return at once with nothing new: the person is told already
- **One wait per worker.** Before you start another for it, see that the earlier one ended. When
  that worker's report is checked (the supervisor's 5), stop any wait still running for it with
  `TaskStop`
- It only reads: it types nothing into the pane and is never a loop or a `sleep`

## No idle worker left

When the supervisor's 2 finds no worker, ask the person **once** whether to open new worker
panes, and how many — one question covers several. Open one only on their yes, or when they asked
you for it. A new pane stands beside yours, in your own tab: a new tab or workspace is the person's
to ask for. On a yes, for each pane, three steps.

1. Before each split, read your own pane's layout to choose the direction:

       herdr pane layout --pane "$HERDR_PANE_ID" | jq '.result.layout.panes[] | select(.pane_id == env.HERDR_PANE_ID) | .rect'

   `rect` is your pane's size in cells — not `result.layout.area`, which is the whole tab's and
   does not shrink when you split. A cell is about twice as tall as it is wide: the direction is
   `right` when `width` is at least twice `height`, and `down` otherwise. Yours shrinks with every
   split, and a row of unusably narrow columns is what reading it again is for. If it prints
   nothing and `$HERDR_PANE_ID` is set, herdr failed or your pane is not in the layout it lists:
   use `down` and tell the person that you could not read your pane's size, with what herdr said. **If `$HERDR_PANE_ID` is unset, open nothing**
   — there is no pane of yours to split — and tell the person this shell does not stand in a pane of
   herdr's
2. Split it. The pane named here is **yours** — without `--pane` the split lands on whatever pane
   the person has in front of them — and the new pane does not take the focus:

       herdr pane split --pane "$HERDR_PANE_ID" --direction <direction> --cwd "<root>" --no-focus

   `<root>` is the `root dir` of the supervisor's 2. It stands in double quotes: a path holding `"`,
   `$`, a backtick or `\` is not one this line can carry — build none, and tell the person which
   path it is. It reaches herdr as `--cwd`, not through a shell, so a `!` in it is no trouble. The
   answer is JSON; the new pane's id is `.result.pane.pane_id`
3. Start Claude Code in the new pane:

       herdr agent start <name> --kind claude --pane <new-pane> -- --model <model>

   `<model>` is the model picked in the supervisor's 2-1. **Nothing else after `--`:** no `-p`, no
   `--dangerously-*`, no `--permission-mode`. `<name>` is herdr's own name for the agent — not its
   `ListAgents` name, and it has to be free: `worker-<n>`, with the smallest `<n>` (from 1) that
   no `name` among the live agents holds

       herdr agent list | jq -r '.result.agents[].name // empty'

   `agent start` takes a pane that stands at its shell prompt, and returns once Claude Code takes
   input — so that is the whole start, with no second look to tell. It waits at most 30 seconds:
   **never lengthen it with `--timeout`**

**If herdr refuses** — no room for a split, or `agent start` gives up — open no more, and do not
try the same pane again. Tell the person how many opened and what herdr said. Close nothing: a pane
that stands without Claude Code in it is theirs to close, so name it. A question that stands in a new
pane (trusting the folder, say) is theirs to answer: tell them which pane it is.

When all are open, look at `ListAgents` once more. The new row is a worker like any other (the
supervisor's 2) — send to it as in 3. If it does not show yet, look once more after your next
step, as its own call.

## Codex workers

A Codex worker is an interactive `codex` session in a herdr pane, not a Claude review subagent. Use
this path when the assignment says `Worker: codex`. The Claude session map above has no Codex
records: do not add them to it, do not pair them with `agent_session`, and do not try to resume
them through `moai-recover`. Typing into its pane is the same two places as for a Claude worker —
its window and its assignment — with the steps below.

Read `../moai-supervise/references/codex-workers.md` for the shared Codex model and review rules.

### Find the Codex pane

Two reads name the candidates — the panes that stand in this repository:

    git -C "<root>" worktree list --porcelain
    herdr pane list | jq -r '.result.panes[] | [.pane_id, .cwd, .foreground_cwd] | @tsv'

A pane is a candidate when its `cwd` or `foreground_cwd` is the root or a path the first line names
after `worktree` (compare real paths), and it is not `$HERDR_PANE_ID` — your own pane is never one.
Then, for each candidate, as its own read:

    herdr pane process-info --pane <pane> | jq -r '.result.process_info.foreground_processes[] | [.pid, .cwd, (.argv | join(" "))] | @tsv'

It is a Codex pane only when **exactly one** foreground process has a first `argv` word whose
basename is `codex` — a full path ending in `/codex` counts — and that process's `cwd` is the root or
a worktree the first read named. A host or child such as `codex-code-mode-host`, and an npm
launcher `node …/bin/codex`, are not that process. herdr's own `agent` value for the pane is a hint
read from the screen: it never makes a pane a Codex pane, and no pane is ruled out by it. A pane
with none or several such processes is no candidate. Before each input the step that types reads the
pane's process, its cwd and its box again; never trust a tab title or an earlier pid.

### Open a Codex worker

Ask once before opening a pane — the question of "No idle worker left" covers it — and open only on
their yes. Choose the direction and split as its steps 1 and 2 do, then start Codex in the new pane
where that skill's step 3 starts Claude Code:

    herdr agent start <name> --kind codex --pane <new-pane> -- --model <codex>

`<codex>` is `codex` in `moai models --json`, the person's own choice. **Nothing else after
`--`.** `<name>` is the next free `worker-<n>`, as there. If herdr refuses, or `agent start` gives
up, open no more, close nothing and tell the person, as there. Read the new pane's start screen in a
separate call — folder trust, hooks trust and any permission prompt are the person's to answer: tell
them which pane shows it. The first assignment may go into a fresh box that passed the checks below.

### Is the Codex input box empty

    herdr pane get <pane>
    herdr pane read <pane> --source visible --lines 40

`pane get` must show `scroll.offset_from_bottom` `0`: a pane the person has scrolled up to read is
theirs. herdr's `agent_status` is not the Codex idle test, as cmux's `surface.input_state` is not:
it reads a pane's screen and sees no Codex draft, question or menu for certain, and herdr's own
Codex integration is not installed on every machine.

The lowest current composer starts with `›` (U+203A) and an ordinary space (U+0020).
Its empty placeholder is `Ask Codex to do anything`. A past user message also starts with
`›`: read the bottom input area, not any matching line in the conversation.

The placeholder alone is not an idle box. During a response it can remain visible beside
`Working` and a spinner; a past `Worked for …` is different. Do not type while a current
response, draft (including continued lines), approval prompt, unanswered question, slash
menu or work directory menu is visible. A cropped or contradictory screen is the person's:
do not type; tell them which tab or pane and what could not be read.

Codex is absent from the Claude session map. Just before typing, re-read the process list
and check a live Codex PID: use cmux top's `cmux_process_pids`, tmux's `pane_pid` and
its process tree, or herdr's `pane process-info` (its `argv`), with `ps -p <pid> -o args=`. Check the first executable's basename is
`codex`; a truncated `comm` or a child such as `codex-code-mode-host` is not that proof, nor
is an npm install's `node …/bin/codex` launcher — the native `codex` it starts is.
Require that PID, a clear empty composer and the completed report checked by the supervisor
(or a fresh startup screen before its first assignment) together. A shell under a dead
Codex's old composer is not a box to send work into.

cmux's `surface.input_state` can partly recognize Codex drafts and dialogs, and guards can
refuse a paste. They can also leave stale lifecycle values, miss questions or menus, or read
`empty` while Codex is working. Do not use that state as the Codex idle test and do not rely
on a paste refusal to protect a draft: a fresh unregistered agent can accept text over it.
If any check is unclear or any input is refused, do not type again; ask the person.

### Clear the Codex window

Only after `Report-checked:`. If you labelled that pane ("Label the pane"), take the label off first,
before you read anything below. Then, just before typing, read the live Codex process and an empty box
in that pane. Type the command text, and do not assume a newline is Enter:

    herdr pane send-text <pane> '/clear'
    herdr pane read <pane> --source visible --lines 40
    herdr pane send-keys <pane> enter
    herdr pane read <pane> --source visible --lines 40

Each is its own call. A read right after the typing can still show the screen from before it —
0.8.0 live: the first read had no `/clear` in it, the next one did. If the first read does not show
`/clear`, read once more as its own call, and do not type again; press no Enter until a read shows
`/clear` in the composer — if a second read does not show it either, stop and tell the person.
Before the Enter, the composer holds `/clear` and nothing else — if it
does not, stop and tell the person. Never guess an Enter count: this one is the only key this skill
presses. Require a fresh screen in the same cwd and an empty composer before assigning work. An
unexpected menu, question or permission prompt belongs to the person: tell them which pane shows it,
and read the screen again after they answer. If a command remains typed, a screen is cropped or herdr
refuses any input, stop and tell the person. Do not resend the command or paste the work over it.

### Paste the assignment

Use the supervisor's `message()` assignment fields, with `<codex>` as the model in `Model:` (not a
Claude model), plus `Worker: codex`. Replace the steps-file path in the first line with the
**absolute** path to `references/worker-codex.md` beside the supervisor skill. The last line is
`from: <supervisor name>`. If `.moai/config.toml` has `[supervise] extra_lines`, those lines go just
before it — `moai -C "<root>" supervise message <id>` assembles the whole message with them, flags
as its `--help` lists. Save the whole message in the scratchpad. Label the pane as "Label the pane"
says, with the pane's agent name in herdr as `<worker>`. Paste only after you read the live process,
its cwd and the empty box again, just before:

    herdr agent prompt <pane> "$(cat <file>)"

The whole text is one argument — herdr pastes it into the composer as one message and presses Enter
once — with no `--` before it and no `--wait`, as "When a message does not arrive" says. If herdr
refuses or errors, do not try again: tell the person what herdr said and which pane may hold the text
unsent. If the paste went in and the work did not start, the message is already in the box: do not
paste again.

### Watch the epic for the Codex report

Before sending, record the latest `journal[].ts` of `moai -C "<root>" show <epic> --json`
(an empty journal uses `1970-01-01T00:00:00Z`). Arm a `Monitor` with
`moai -C "<root>" watch <epic> --since <timestamp>`; it prints one JSON event containing
`head`, `ts`, and a resumable `cursor`. It returns immediately for a matching existing
note — `--since` is inclusive, so an event at the recorded timestamp may be a note you
already handled: check it, and if so re-arm with its `cursor`. To continue, start the next monitor with `--cursor <cursor>`. Keep the cursor on
expiry; identical notes in the same second are one event. A failed read is an alert.
Watch the backlog until `Unfolded:`, then watch its new epic from the beginning. On
`Decision needed:` ask the person, on `Review-ready:` start review, and on `report:`
check the final report and write `Report-checked:`. Never poll the worker screen.
