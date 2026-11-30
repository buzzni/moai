---
name: moai-recover
description: Use in Claude Code when the person asks to bring back the sessions of this repository that died — after a restart, an OOM kill or a crash — so the supervisor and its workers carry on where they stopped. Finds the dead sessions, draws the state each was in, points out background work that never returned and broken target links, and resumes each one in a new tmux pane, cmux tab or herdr pane, or prints the command to type. Triggers on "recover the sessions", "bring the sessions back", "resume the dead sessions", "되살려", "세션 복구", "이어 가게 해".
---

# moai-recover — bring back the sessions that died

Use this when the person asks for it: the sessions of this repository — a supervisor, its
workers — died together, after a restart, an OOM kill or a crash, and the person wants them
to carry on. **Their asking is the yes:** inside tmux, cmux or herdr you open the panes without asking
again.
None of this is a moai command; it is you reading Claude Code's own records and typing where
the person can watch.

## What never happens

- **No headless run.** A session you bring back is an ordinary interactive `claude --resume`
  the person can see and type into. Never `claude -p`, never a `--dangerously-*` flag, never
  `--permission-mode`
- **Nothing is killed.** Never `kill-server`, `kill-session` or `kill-pane`, never `pkill`
  or `killall` aimed at tmux (hook rule 4); inside cmux never `close-surface`, `close-workspace`
  or `close-window`, and never `--force`; inside herdr never `pane close`, `tab close`,
  `workspace close` or `server stop`, and no `--focus` — the person's screen stays theirs. A
  session that is alive is left alone
- **Only the panes you opened.** Type only into a pane this skill opened, by the `%N` that
  `split-window` printed — every call names it, `-t <pane>`. Inside cmux it is the surface UUID
  `new-split` printed, `--surface <surface>`. Inside herdr it is the pane id `pane split` printed
  (`.result.pane.pane_id`), named in every call after it; your own pane, `$HERDR_PANE_ID`, is named
  in one place, to read its layout and split it
- **Never over the person's words.** Paste only into an empty input box ("Is the input box
  empty" below); otherwise tell the person
- **No polling.** Every look is one look; the next comes after your next step, as its own
  call — never a loop, never a `sleep`
- **Their work stays as it is.** No commit, no checkout, no stash, no build, no `moai` write —
  what a dead session left is for that session to pick up

## Is the input box empty

Inside tmux:

    tmux display -p -t <pane> '#{pane_in_mode} #{pane_dead}'
    tmux capture-pane -p -e -t <pane>

The first line prints two values. The first is `1` while the person is scrolling the pane (copy
mode) — keys you send then go to tmux's copy mode, not to Claude Code, so a pane in a mode is
theirs: do not type. The second is `1` once the pane's program has exited — a pane a moai skill
opened keeps its last screen under `remain-on-exit` and takes no keys: the session there is
dead, so do not type. When it prints neither value, the pane is gone: do not type either.
Claude Code's input box is the line that starts with `❯`, under the conversation, between two
`─` rules. **Empty** is `❯` followed by nothing, or by Claude Code's dim placeholder — `-e`
keeps the colours, and the placeholder is drawn dim (SGR `2`, or a grey foreground) where the
person's text is not. Anything else — a word, a pasted block, a half-typed command — is the
person's, and if you cannot tell the placeholder from their draft, it is theirs. A pane with
no `❯` box at all (a shell prompt, a dialog) is not a box to type into either. **Even an empty
box counts only while the session map, run again just before, still reads that session
`alive` in that pane** — the screen alone cannot tell: in a pane the person opened, a Claude
Code that was killed keeps its last frame, box and all, above the shell it ran in, the second
value stays `0`, and the keys go to that shell.

Inside cmux:

    cmux rpc surface.input_state '{"surface_id":"<surface>"}'

cmux reads Claude Code's input box off that surface's screen. The box is **empty** only when
the answer's `state` is `empty` and its `waiting_on_human` is `false`, and the session map, run
again just before, still reads that session `alive` in that tab — cmux reads the screen alone,
and a tab whose Claude Code has ended can still show its last box, and read `empty`, while a
shell has the keyboard. `draft` is text someone typed or pasted — the person's, even a half-typed
word. `dialog` is a prompt or a menu standing where the box was. `unknown` is a screen cmux
cannot read as Claude Code's — a shell prompt, a process that ended. `waiting_on_human` is cmux's
note that the session last asked the person something — a permission prompt, a question — and
it can stay `true` after an API error or an interrupt. None of these is a box to type into, and
neither is an error or an answer without `state`.

Inside herdr:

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

The session map is the lines of 1 below, run again. Inside herdr its `pane` column reads `-` (it
is for tmux and cmux): the pair is the `sessionId`, the one `agent get` gives as `agent_session.value`.

**When it is not empty, do not paste.** Tell the person which pane holds what — the words in it
are theirs.

## 1. Find the dead

Claude Code keeps one record per process under `~/.claude/sessions/`, and a process that dies
leaves its record behind. The lines below print one row per record, tab-separated:

    state  name  pane  status  cwd  sessionId  saycode

```sh
python3 - <<'PY'
import glob, json, os, re, subprocess, sys
def out(*cmd, **env):
    try:
        return subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, universal_newlines=True, env=dict(os.environ, **env), timeout=10).stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        return ""
linux = os.path.isdir("/proc/self")
def stat(pid):
    try:
        with open(f"/proc/{pid}/stat") as f:
            text = f.read()
        return text[text.rindex(")") + 2:].split()
    except (OSError, ValueError):
        return []
def started(pid):
    if linux:
        fields = stat(pid)
        return fields[19] if len(fields) > 19 else ""
    return " ".join(out("ps", "-p", str(pid), "-o", "lstart=", LC_ALL="C", TZ="UTC").split())
def device(path):
    try:
        return os.stat(path).st_rdev if path else 0
    except OSError:
        return 0
def tty(pid):
    if linux:
        try:
            return int(stat(pid)[4]) & 0xFFFFFFFF
        except (IndexError, ValueError):
            return 0
    t = out("ps", "-p", str(pid), "-o", "tty=")
    return device("/dev/" + t) if t.strip("?") else 0
def nested_multiplexer(pid):
    # Inspect process names and parents only, never another process's environment.
    seen = set()
    while pid > 1 and pid not in seen:
        seen.add(pid)
        line = out("ps", "-p", str(pid), "-o", "ppid=", "-o", "comm=")
        fields = line.split(None, 1)
        if len(fields) != 2:
            return True
        try:
            pid = int(fields[0])
        except ValueError:
            return True
        name = os.path.basename(fields[1].strip()).lower()
        if name in ("cmux", "cmux dev"):
            break
        if name in ("screen", "tmux", "zellij") or name.startswith("screen-") or name.startswith("tmux:"):
            return True
    return False
mine = os.environ.get("TMUX")
if mine and mine.startswith("/tmp/cmux-"):
    mine = None
cmux = not mine and bool(os.environ.get("CMUX_SURFACE_ID"))
surfaces = {}
def walk(o):
    if isinstance(o, dict):
        for p in o.get("cmux_process_pids") or []:
            surfaces[p] = o.get("id")
        o = list(o.values())
    for v in o if isinstance(o, list) else []:
        walk(v)
if cmux:
    try:
        walk(json.loads(out("cmux", "--json", "--id-format", "both", "top", "--all")))
    except ValueError:
        print("cmux top gave no answer, so no session is matched to a surface", file=sys.stderr)
rows = []
for path in sorted(glob.glob(os.path.expanduser("~/.claude/sessions/*.json"))):
    try:
        with open(path) as f:
            r = json.load(f)
        pid = int(r["pid"])
    except (OSError, ValueError, KeyError, TypeError):
        continue
    start = started(pid)
    alive = bool(start) and start == " ".join(str(r.get("procStart")).split())
    told = r.get("tmux") or ""
    tmux = told if re.search(r":@\d{1,6}\.%\d{1,6}$", told) else ""
    pane = tmux.rpartition(".")[2] if tmux else ""
    if r.get("entrypoint") == "remote_mobile":
        pane = ""
    elif alive and (mine or cmux) and r.get("kind") not in (None, "interactive"):
        pane = ""
    elif alive and pane and mine:
        here = tty(pid)
        if not here or here != device(out("tmux", "display", "-p", "-t", pane, "#{pane_tty}")):
            pane = ""
    elif alive and cmux:
        pane = surfaces.get(pid)
        if (told and not told.startswith("cmux:")) or (pane and nested_multiplexer(pid)):
            pane = ""
    rows.append((alive, pane, r))
if rows and not any(alive for alive, _, _ in rows):
    sys.exit("no record reads alive, not even this session's own: this shell cannot read process start times (a sandbox, or no ps), so act on no row")
claimed = [pane for alive, pane, _ in rows if alive and pane and (mine or cmux)]
for alive, pane, r in rows:
    if alive and claimed.count(pane) > 1:
        pane = ""
    saycode = "saycode" if r.get("entrypoint") == "remote_mobile" else ""
    cols = [r.get("name"), pane, r.get("status"), r.get("cwd"), r.get("sessionId"), saycode]
    print("\t".join(["alive" if alive else "dead"] + [str(c or "-") for c in cols]))
PY
```

- **No row at all, and a line saying no record reads alive** — not even your own: this shell
  cannot tell live from dead (a sandbox that hides other processes, say). Bring nothing back;
  tell the person what it said
- A **candidate** is a `dead` row with a `sessionId` whose `cwd` is the root or one of the
  worktrees `git worktree list` names. Two dead records with the same `sessionId` are one
  candidate
- **Drop it when it is back already** — a live row carries the same `sessionId` (`--resume`
  keeps the id), **your own row included**: a session the person resumed first and then asked
  for this is back already, and resuming it again puts one conversation in two windows. In a
  worktree, also drop it when a live row other than your own stands in that same `cwd`. The
  root is not such a place — several live sessions stand there at once, and one of them being
  alive says nothing about the dead one
- **Drop it when its conversation was left after it died.** Another process resumed it and
  ran `/clear` (or `/new` or `/reset`), or moved to another conversation with `/resume`
  (or `/continue`): that process's record carries the conversation it went to, so no live
  row carries the old id any more. Resuming it brings back a conversation already left
  behind. Its transcript does not say so; `~/.claude/history.jsonl` logs the command under
  the id it left. Give the lines below the candidates' `sessionId`s; they print each id left
  after its transcript last moved, with the command and its UTC time, tab-separated. Do not
  resume those, but name them under the table in 2. The lines written while interrupting a
  running turn within ten seconds of the command do not count as moving; a conversation
  that moved again later is not printed. A `/resume` picker can be cancelled, and a
  conversation deliberately resumed after `/clear` can die before writing a line — both
  can look left here, so bring one back when the person names it

```sh
python3 - <sessionId> … <<'PY'
import glob, json, os, sys
from datetime import datetime, timezone
wanted = set(sys.argv[1:])
cleared = {}
try:
    with open(os.path.expanduser("~/.claude/history.jsonl"), encoding="utf-8", errors="replace") as f:
        for line in f:
            try:
                h = json.loads(line)
                words = str(h.get("display", "")).split()
                if words and words[0] in ("/clear", "/new", "/reset", "/resume", "/continue") and h.get("sessionId") in wanted:
                    sid, stamp = h["sessionId"], int(h["timestamp"])
                    if sid not in cleared or stamp > cleared[sid][0]:
                        cleared[sid] = (stamp, words[0])
            except (ValueError, KeyError, TypeError, AttributeError):
                continue
except OSError:
    pass
def moved(sid):
    last = ""
    for path in glob.glob(os.path.expanduser(f"~/.claude/projects/*/{sid}.jsonl")):
        try:
            with open(path, encoding="utf-8", errors="replace") as f:
                for line in f:
                    if '"timestamp"' not in line:
                        continue
                    try:
                        t = json.loads(line).get("timestamp")
                    except (ValueError, AttributeError):
                        continue
                    if isinstance(t, str) and t > last:
                        last = t
        except OSError:
            continue
    if not last:
        return 0
    return datetime.fromisoformat(last.replace("Z", "+00:00")).timestamp() * 1000
for sid in sorted(cleared):
    stamp, command = cleared[sid]
    if stamp + 10000 > moved(sid):
        try:
            when = datetime.fromtimestamp(stamp / 1000, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        except (OverflowError, OSError, ValueError):
            when = str(stamp)
        print(f"{sid}\t{command}\t{when}")
PY
```

- **Drop old crashes.** Records of earlier deaths stay too. Keep the candidates whose
  transcript (below) last moved around the same time; name older ones under the table in 2,
  and bring one back only if the person says so
- When several candidates stand in the same `cwd`, ask the person **once** — one question
  for all of them — which to bring back

`<root>` and `<cwd>` stand in double quotes on every shell line here, so a path with a
space stays one word. Double quotes still read `"`, `$`, a backtick and `\`: a path holding
any of them is not one these lines can carry — build none, and tell the person which path
it is. A Windows path (`C:\Users\…`) is the one exception for `\`: double quotes keep a
single `\` between two names as it is. Inside cmux's `--command '…'` the path sits inside
single quotes as well: write each `'` in it as `'\''` there.

If a candidate still standing after the drops above has a `cwd` holding any of those
characters, build no shell line on that `cwd` — no `git -C`, `readlink` or `test -e` in 2
and 3, no pane or tab, no line of 8. Tell the person its path and `sessionId`, so they can
quote it by hand and bring it back themselves.

**A Saycode session** comes back through Saycode (9), never in a pane — resumed in a pane, its
conversation would run outside Saycode while the Saycode session stays ended. Its transcript
(below) says which candidate is one: its lines carry `"entrypoint":"remote_mobile"`, where a
session opened in a terminal carries `"cli"`. That holds outside Saycode too, and for a
session that died in the middle of a turn.

Its Saycode id comes from Saycode. **Inside Saycode** — `SAYCODE_AGENT_ENV` is `1` in your
shell and `happy agent whoami` answers `"ok":true` — a session Saycode ran leaves a row behind:

    happy agent ls --status

A row whose `state` is `ended` and whose `directory` is the root or one of the worktrees is a
Saycode session that died. Pair it with a Saycode candidate by what it last said: its
`lastAgentText` is the start of the last assistant text in that candidate's transcript (2).
It is empty for a session that died in the middle of a turn — pair that one by its `summary`
against what the transcript was doing, and ask the person when two rows could match. Name an
ended row that pairs with no candidate to the person apart, with its `summary`. A Saycode
candidate left without an id — outside Saycode, or paired with no row — is still never
resumed in a pane: the person reopens it from Saycode's session list (9).

**A session's transcript** is `~/.claude/projects/<slug>/<sessionId>.jsonl`, one JSON object
per line. The slug is a directory with every character that is not a letter or a digit
turned into `-` (`/home/me/repo/.worktrees/moai-ab12` is `-home-me-repo--worktrees-moai-ab12`).
Which directory is not fixed: a worker that entered its worktree from the root has kept its
transcript under the root's slug on one Claude Code version and under the worktree's on
another, so do not work the slug out — find it by id:

    ls ~/.claude/projects/*/<sessionId>.jsonl

**When the records are gone too**, look under the root's slug and under each worktree's slug
for every `*.jsonl` that last moved around the time they died — the root's slug may hold the
supervisor's and a worker's both, so not only the newest one. A line's `cwd` and `sessionId`
say where that session last stood and which id to resume; its `timestamp` says when it last
moved.

## 2. Draw the state each was in

Read each candidate's transcript from the end — the last user line and the last assistant
line — and look at where it stood:

- **Role.** The supervisor's transcript runs `moai-supervise`; a worker's holds the
  supervisor's message naming `references/worker.md`. A session that is neither is brought
  back the same way, as a worker
- **Work.** The issue or epic id it held, and what it was doing or waiting for — a report,
  a review, a person's decision, a build
- **Died at** — the `timestamp` of its last line
- `git -C "<cwd>" status --short` — what it left uncommitted. In the root, leave `.moai/` out:
  the supervisor's steps commit the tracker once an epic closes or a round stops, so rows wait
  there by design, and they are every session's, not this one's
- `moai show <id>` — a `Next:` note on that id says where the session meant to go on

Show the person **one table**, a row per session: role, name, `cwd`, work id, what it was
waiting for, died at, uncommitted files — and the Saycode id of a Saycode session.
Under the table, name in one line what 1 dropped as left or as an older crash — not what is
back already: each `sessionId` and `cwd`, with the command and UTC time for a conversation
left, or that it is an older crash. Bring one back when the person names it. Then go on —
they asked for recovery already.

## 3. Point out what died with it

- **Background work that never returned.** A background launch is an `Agent` or `Bash`
  `tool_use` whose result reads `Async agent launched` (with its `agentId`), `Command running
  in background with ID: <id>`, or — a command that ran past its timeout —
  `moved to the background (ID: <id>)`. Whether the input carries
  `"run_in_background": true` differs by version and the timeout case carries nothing, so read
  the result; when it ends, a later user line carries a
  `<task-notification>` whose `<task-id>` is that id. A launch with no such line after it died
  with the session — the resumed session will never hear from it, and what it
  changed is uncommitted in that session's `cwd`
- **A broken target link.** In the root and each worktree, `target` may be a link to
  `/tmp/cargo-target/<name>`, and a restart can empty `/tmp`:

      readlink "<cwd>/target"
      test -e "<cwd>/target" || echo dangling

  Make the directory again, `mkdir -p /tmp/cargo-target/<name>`, so builds land there. The
  build output is gone: `./target/release/moai` needs `cargo build --release` before anything
  calls it. Do not build it yourself — the resumed session does

## 4. The text each one gets

One block per session, written to a file in your scratchpad:

    Recovery: this session died at <time> (<what happened>) and was resumed.
    - Background work that never returned: <each launch and what it was for>. It is dead,
      do not wait for it; what it changed is uncommitted in <cwd>.
    - git status --short in <cwd>: <files, or clean>.
    - target -> /tmp/cargo-target/<name> was gone and is made again; build before you
      call ./target/release/moai.
    Go on from where you stopped: <work id>, <what it was waiting for>.

Leave out a line that does not hold. The supervisor's block adds one line: **the workers are
back in new sessions and their names may have changed — run `ListAgents` again** before you
send or wait for a report.

**Workers first, the supervisor last**, in every way below — the supervisor's `ListAgents`
has to see the workers when it starts. A Saycode session is back only once the person
reopens it (9), so when a worker is one, give the person its line first and open the
supervisor's pane — or print its line — only after they say that worker is back.

## 5. Inside tmux — open a pane each

`$TMUX` is set in your shell and does not start with `/tmp/cmux-` (that one is cmux's stand-in —
6 below). For each session that is not a Saycode session (9), in that order. The panes open in
the window of `$TMUX_PANE` — inside a session Saycode's daemon started, that is the daemon's
pane, not yours — so say which window they are in:

    tmux split-window -P -F '#{pane_id}' -t "$TMUX_PANE" -c "<cwd>" 'claude --resume <sessionId>' \; set-option -p remain-on-exit on
    tmux select-layout -t "$TMUX_PANE" tiled

**No other flag**, and keep the double quotes around `<cwd>` — a path with a space stays one
argument. A `--resume` that fails at once (no such conversation) keeps its pane and its error.

The first line prints the new pane's id (`%N`), the `<pane>` below. The `set-option` after
`\;` runs in the same tmux call, on the new pane, before the program can exit — set in a call
of its own, a program that ended at once would have taken its pane, and what it said, with it.
`remain-on-exit` keeps the pane when the program exits: its last screen stays readable,
`#{pane_dead}` reads `1`, and tmux refuses pastes aimed at it and drops keys — nothing you send
lands in a shell under a dead session, though `send-keys` still exits `0`. A dead pane stays
until the person closes it; never kill it.

Then, as a separate call, look once: when its `❯` box shows and is empty
("Is the input box empty" above), paste the block:

    tmux load-buffer -b moai-recover <file>
    tmux paste-buffer -p -d -b moai-recover -t <pane>
    tmux send-keys -t <pane> Enter

In a pane you opened here, the session map's `pane` for the resumed session may stay `-`:
Claude Code records its tmux pane once, as it starts, and can miss it under load. There its row
reading that `sessionId` `alive` is what "alive in that pane" asks — the `%N` is the one
`split-window` printed. If the box has not shown yet, look again after your next step. A prompt
in the pane (trusting the folder, say) is the person's to answer — tell them which pane. When
all are open, tell the person which pane is which session.

## 6. Inside cmux — open a tab each

`CMUX_SURFACE_ID` is set in your shell, `$TMUX` is not or is cmux's stand-in
(`/tmp/cmux-…`), and `HERDR_ENV` is not `1` (a herdr running in a cmux tab is 7) — and the cmux
is 0.65.0 or later:
`cmux capabilities` lists `surface.input_state` in its `methods`. On an older cmux, tell the
person that this way needs cmux 0.65.0, and go to 8; when it prints an error instead of a
`methods` list, tell them what it said, and go to 8. For each session that is not a Saycode
session (9), in that order:

    cmux --id-format both new-split right --surface "$CMUX_SURFACE_ID" --command 'cd "<cwd>" && claude --resume <sessionId>'

If `<cwd>` contains `!`, do not build this command: tell the person the path and sessionId, because the destination interactive shell can expand it. **No other flag**, and keep the double quotes around `<cwd>` inside the single ones;
write each `'` in the path as `'\''` there. It prints `OK surface:<n> (<UUID>) workspace:<n> (<UUID>)` — the first UUID
is the new tab, the second your workspace. The command is typed into the tab's shell, so the
shell stays when `claude` exits, and the split does not take focus. **If cmux refuses a split**
— no space for a new pane, as every split lands in your row, or it cannot find your tab in the
workspace this session started in — open no more: the sessions left, the supervisor among them,
get the lines of 8, and tell the person what it said. When all are open, even the splits out
once:

    cmux rpc workspace.equalize_splits '{"workspace_id":"<workspace UUID>"}'

Then, as a separate call per tab, look once: when its box is empty ("Is the input box empty"
above — the session map reads the resumed session `alive` in that tab), paste the block:

    cmux paste --surface <surface> --submit - < <file>

The lone `-` reads the file from stdin. If cmux refuses — someone's words or a dialog in the
box — do not try again; tell the person. If it warns that the text was pasted but the submit key
was not sent, do not paste again either: tell the person the block stands unsent in that tab's
box. If the box has not shown yet, look again after your next step. A prompt in the tab (trusting
the folder, say) is the person's to answer — tell them which tab. When all are open, tell the
person which tab is which session.

## 7. Inside herdr — open a pane each

`HERDR_ENV` is `1` and `$HERDR_PANE_ID` is set in your shell, and `$TMUX` is not set or is cmux's
stand-in (`/tmp/cmux-…`) — a real tmux inside a herdr pane is 5, and a herdr inside a cmux tab is
this one. This way needs herdr 0.8.0 or later. Look once, before the first pane:

    herdr --version
    herdr pane current --current

If the version is older than 0.8.0, tell the person that this way needs herdr 0.8.0, and go to 8.
When either line prints an error instead — a socket it cannot reach, a sandbox — tell them what it
said and go to 8: an error says nothing about the version. `$HERDR_PANE_ID` unset means this shell
does not stand in a pane of herdr's, so there is no pane of yours to split: say so, and go to 8.
For each session that is not a Saycode session (9), in that order, read your own pane's size, split
that pane, then start Claude Code in the new one. Every split narrows your own pane, so choose the
direction each time:

    herdr pane layout --pane "$HERDR_PANE_ID" | jq '.result.layout.panes[] | select(.pane_id == env.HERDR_PANE_ID) | .rect'
    herdr pane split --pane "$HERDR_PANE_ID" --direction <direction> --cwd "<cwd>" --no-focus
    herdr agent start <name> --kind claude --pane <new-pane> -- --resume <sessionId>

`rect` is your pane's size in cells. A cell is about twice as tall as it is wide: the direction is
`right` when `width` is at least twice `height`, and `down` otherwise. If the read prints nothing,
use `down` and tell the person that you could not read your pane's size. The split prints JSON; the
new pane's id, `<new-pane>`, is `.result.pane.pane_id`. It does not take
the focus, and the person's screen stays as it is. `--pane "$HERDR_PANE_ID"` is not optional: a
split that names no pane lands on the pane the person has in front of them. `<cwd>` stands in double
quotes (1) and reaches herdr as `--cwd`, not through a shell, so a `!` in it is no trouble.
`<name>` is herdr's own name for the agent, not the session's: `worker-<n>`, with the smallest `<n>`
(from 1) that no `name` among the live agents holds, read just before each start:

    herdr agent list | jq -r '.result.agents[].name // empty'

**Nothing after `--` but `--resume <sessionId>`**, as in 5 and 6. `agent start` takes a pane that stands at its shell prompt and returns once
Claude Code takes input, after 30 seconds at most: **never lengthen it with `--timeout`**.
**If herdr refuses** — no room for a split, or `agent start` gives up or prints an error (a
`--resume` that fails at once, no such conversation, is one) — open no more, and do not try the same
pane again. When the split made a new pane, look once at it as its own call before that session is
handed any line:

    herdr agent get <pane>

A slow start or a folder question can still bring Claude Code up there. When `agent` reads `claude` and
`agent_session.value` is that `sessionId`, the session is open: do not hand out its line, and do not
start it again. Otherwise it gets the lines of 8. Either way, the sessions left, the supervisor among
them, get the lines of 8. Tell the person how many opened, what herdr said, and which pane stands
without Claude Code in it; close nothing — that pane is theirs to close. With the line of 8 for a session whose pane was
opened, tell the person to look at that pane before typing the line: if Claude Code came up there
with that session, it is already open, and the line is not typed.

Then, as a separate call per pane, look once: when its box is empty ("Is the input box empty"
above — the session map reads the resumed session `alive`, and `agent get` gives the same
`sessionId`), paste the block:

    herdr agent prompt <pane> "$(cat <file>)"

The whole text is one argument; herdr pastes it into the box as one message and presses Enter once.
**Put no `--` before it** (0.8.0 reads `--` as an unknown option) and **do not add `--wait`**: it
holds your call open for the session's whole turn. If herdr refuses or errors, do not try again;
tell the person which pane and what herdr said — the block may stand in its box. If the box has not
shown yet, look again after your next step, as its own call. A question in the pane (trusting the
folder, say) is the person's to answer — tell them which pane. When all are open, tell the person
which pane is which session.

## 8. Outside tmux, cmux and herdr — say what to type

None of the ways above stands: open nothing. Print, per session in the same order, the line the
person types in a terminal of their own, and under it the block to paste once its box shows:

    cd "<cwd>" && claude --resume <sessionId>

If `<cwd>` contains `!`, do not print this command: tell the person the path and sessionId so they can quote it themselves. The destination is an interactive shell, which can expand `!` even inside double quotes.

A Saycode session gets the line of 9 instead.

## 9. Saycode sessions — say how to reopen them

No `happy agent` verb brings an ended session back, and you open none in its place — a new
session from `spawn` is not the one that died. The person reopens each, in the same order as
above: in Saycode's session list, or in a terminal of their own:

    happy resume <saycode id>

It resumes the conversation in the path Saycode saved, **in the foreground of the terminal
that runs it** — so never run it yourself; print it, and under it the block of 4 to paste once
its box shows. A session with no Saycode id (1) has only the session list: name it by its
`cwd`, its `sessionId` and what it was doing. Whether it comes back under the same Saycode id
is not verified: add to the supervisor's block that it reads `happy agent ls --status` again
before it sends.
