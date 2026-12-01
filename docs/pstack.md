# pstack on moai

pstack is a set of playbooks for coding agents, written by Lauren Tan and published in `cursor/plugins`. moai carries its text at one pinned commit and runs it on the tracker. This page covers what moai carries, how to use it, where moai's own rules differ, and how it is updated.

You only meet pstack when your split rule is `pstack`. With the default rule no skill is planted and the agents' steps do not change. `moai pstack` itself answers under any rule. The rule itself is in [Working with AI agents](agents.md#how-work-is-split).

## What moai carries

- The text is upstream's, byte for byte, at one commit. `moai pstack` prints the pin, the source and the sizes.
- Each file is stored one of three ways:
  - **embed** — inside the binary
  - **overlay** — inside the binary, and moai's own: one file, the adapter
  - **cache** — too heavy to carry (statechart's scripts, pictures, the logo); fetched on first use
- The tree has the router `poteto-mode` with its playbooks, the principles, the other skills, the agents, the guides and the automations. It also has `deslop`, `control-cli` and `control-ui` from `cursor-team-kit`, the three skills the router names.

```text
$ moai pstack
Pinned   837719080ab799afe01f1ed142f0feb64a6302bf  (2026-11-30T01:09:48-08:00)
Source   https://github.com/cursor/plugins
Digest   3ccaac873f17039869d362f65dd6c71e6a3589113d828afbc8d645bce21173b9
In the binary   144 files, 622,598 bytes
moai's additions   1 files, 28,390 bytes
Fetched on first use   503 files, 5,986,359 bytes
License   pstack/LICENSE: Copyright (c) 2026 Lauren Tan
License   cursor-team-kit/LICENSE: Copyright (c) 2026 Cursor
```

## Turn it on

Set the rule in your user config. `moai split` prints that file's path as `Config`.

```toml
[split]
rule = "pstack"
forge = "local"    # or "github", see below
```

Then plant the skills in each project:

```sh
moai skill install
```

Under the `pstack` rule an install also plants `moai-pstack`, the entry skill. Every other skill is planted as before.

## Use it

In Claude Code, type the entry skill and say what you want:

```text
/moai-pstack fix the crash when the config file is empty
```

It stands where `/poteto-mode` stands upstream. It reads the adapter, then the router, and the router picks one playbook for the request: bug fix, feature, refactoring, perf issue, prototype, investigation and the rest. State lives in the tracker: a playbook's steps are a `Playbook:` note on the issue, evidence is notes, a plan is an epic with `after:` lines.

When you pick up an issue under this rule, moving it from the first column (or back from `done`) into a start column, `moai mv` prints one line on stderr that asks for that note: `pstack: pick a playbook and note it — moai note <id> 'Playbook: <title>'`. Called with `-C` or `--user`, the suggested command carries them too. It does not check whether the note is already there. A move between start columns (`in_progress` to `review` and back), review issues, epics, rows already in that column and `--json` get no line, and the default rule prints nothing new.

Planning with `/moai-plan`, the supervisor and its workers follow the same playbooks when the rule is `pstack`: one issue is one pull request, planned in landing order, verified by an agent that did not write it and runs it at its head as a user would, and landed bottom-up. A verdict covers the patch: it carries over a later change in wording only, and anything else gets one new verifier.

The skill is for Claude Code only. Codex and Antigravity get no `moai-pstack`; asking for it with `--agent codex --with moai-pstack` prints a line saying so. They can still read any file with `moai pstack show`.

### Read the text yourself

```text
$ moai pstack ls playbooks
pstack/skills/poteto-mode/playbooks/authoring-a-skill.md   831  embed
pstack/skills/poteto-mode/playbooks/autonomous-run.md     1977  embed
...
$ moai pstack show bug-fix
### Bug fix
...
$ moai pstack path
/home/you/.cache/moai/pstack/837719080ab7-3ccaac873f17/pstack
```

- `moai pstack` — the pin, the source, the sizes and the two copyright lines
- `moai pstack ls [head]` — every file with its bytes and where it lives; a cache file also says `fetched` or `missing`. `head` is a path prefix, such as `playbooks` or `agents`
- `moai pstack show <name>` — one file, byte for byte. A name is a tree path or a short name such as `poteto-mode`, `bug-fix`, `worker` or `deslop`
- `moai pstack path [name]` — unpack the text into your cache and print where it is
- `--json` on each gives the same facts as data

None of these needs a tracker, and none of them reads or writes your repository.

## The adapter

pstack was written for Cursor. moai adds one file, the adapter, that says what each Cursor word means here: the todolist is the tracker, a plan file is an epic with `after:` lines, the decision log is a note, the PR is the member's branch, the models are moai's `[models]`.

- Read it with `moai pstack show moai`. It is the file `docs/harness/moai.md` in the tree.
- Where the adapter and upstream differ, the adapter wins. Where your repository's own `CLAUDE.md` or `AGENTS.md` states a rule, the repository wins.
- The table of differences lives in that file. It is not copied here, so it cannot go stale.
- The adapter changes none of upstream's text. A test fails when upstream's text uses a Cursor word the adapter does not answer.

## Models under pstack

Under the `pstack` rule, agents pick models by pstack's own roles, not by moai's `[models]` keys. Set them in a `[pstack.models]` table in your user config. Only pstack reads it, so repositories on the default rule do not change.

```toml
[pstack.models]
feature-refactoring = "sonnet | medium"
bug-fix             = "sonnet | medium"
judgment-prose      = "opus | high"
```

| Role | Used for | Default model | Default level |
|---|---|---|---|
| `feature-refactoring` | a feature or a refactor | `opus` | `xhigh` |
| `bug-fix` | a bug | `opus` | `xhigh` |
| `perf-issue` | a performance problem | `opus` | `xhigh` |
| `hillclimb` | climbing a metric | `opus` | `xhigh` |
| `judgment-prose` | reviews, rulings, design calls, docs, commit messages, planning | `opus` | `xhigh` |
| `swarm-workers` | mechanical edits and the verifier | `opus` | `high` |

- A line is `"<model>"` or `"<model> | <level>"`. A model alone keeps the role's default level. Levels are `low`, `medium`, `high`, `xhigh` and `max`.
- A role you leave out runs on upstream pstack's default. `moai models` marks it `pstack`.
- A line moai cannot read prints one warning, and that role falls to the repository's line, else to pstack's default.
- A repository may recommend lines in its own `.moai/config.toml` under a `[pstack.models]` header (not an inline table). Your table wins.
- `[models]` is not read under pstack, except `codex`.
- Agents still raise or lower the level for the job, as pstack does: one step up for the hardest work, one step down for judgment, two or more down for routine work.
- The group steps (`arena`, `interrogate`) keep pstack's default models.
- `/moai-plan` uses `judgment-prose` under pstack, and does not ask for Fable or Opus at `xhigh`.

## Landing work

`[split] forge` decides what "a pull request" is:

| `forge` | The pull request is | Landing |
|---|---|---|
| `local` (default) | the member's branch | merged into its base with `--no-ff`; CI, `gh` and Bugbot steps are skipped with a `Skipped in moai:` line |
| `github` | a GitHub pull request | opened with `gh pr create`, watched, merged with `gh pr merge` |

- `moai split` prints the effective rule and forge, and where each came from. `moai split --json` carries both.
- A repository may recommend either in `.moai/config.toml`; your user config wins.
- The binary does not branch on `forge`. Only the skills do.
- With `github`, landing is yours. A unit waits for your review before it merges.

### Taking over a stalled unit

- When a session dies, or you say "carry on", the supervisor does not hold the unit and work it itself. A held unit confines the supervisor's new rows to its epic (hook rule 1), which blocks replanning across epics. It sends the unit to a worker again.
- A worker that gets a unit again first records its own pick with `moai mv <unit> <its column> --from <its column>` on a line of its own. The pick may still be recorded for the supervisor's or an ended session's id; this line records it for the worker's session and moves nothing. If the row is someone else's or nobody's, it adds `--take -m '<who said yes>'` (hook rule 5), and with no yes in the message it leaves the unit and reports it.
- A unit from a session that died may have stopped at any step. The worker reads its notes and its worktree and goes on from the first step they do not show done.

### Files git ignores

- While subagent workers hold units, the hook reads their picks as the supervisor's and sends its root writes to their worktrees (hook rule 2). Under this rule a file git ignores in the root checkout (a `.gitignore`d `CLAUDE.md`, a local notes folder) is let through: no worktree carries it and no merge brings it back.
- A tracked file still goes through a unit, and a session holding nothing is still refused. Under the default rule nothing changes.

## Cache and offline

`moai pstack path` unpacks every embed and overlay file into `<cache>/moai/pstack/<pin>-<digest>/` and prints the folder named `pstack/` there. `<cache>` is `$XDG_CACHE_HOME` when that is an absolute path, otherwise `~/.cache`. Upstream's text points at its own tree (`../<name>/SKILL.md`, a skill's `scripts/`); this is that tree.

- A second call writes nothing and prints the same line. A file that is gone or changed is written again, alone.
- `path` with no name fetches nothing.
- `path <name>` fetches the cache files at that name, or below it, that are missing. Each comes from `raw.githubusercontent.com/cursor/plugins` at the pinned commit. A file that does not match its sha256 is dropped, never kept.
- Set `MOAI_PSTACK_URL` to fetch from a mirror instead.
- After a fetch, `moai pstack show` prints that file from the cache.

Offline is not an error. The fetch skips, says so on one line, exits 0 and still prints the path:

```text
$ MOAI_PSTACK_URL=http://127.0.0.1:9 moai pstack path skills/statechart
Fetching: pstack/skills/statechart (496 files, 3,306,307 bytes)
Skipped: pstack/skills/statechart (496 files) — offline: io: Connection refused (os error 111)
/home/you/.cache/moai/pstack/837719080ab7-3ccaac873f17/pstack/skills/statechart
```

Everything that is embedded still works. Only the cache steps (statechart's scripts, the pictures) wait for a network; run `path` again when you are back online and only what is missing is asked for. `--json` carries `fetched` and `skipped: [{path, why}]`.

## Known limits

- **The cache is never cleaned.** A new pin makes a new folder next to the old one. Delete an old `<pin>-<digest>` folder by hand when you want the space back.
- **The fetch is still rough at the edges.** On a network that drops packets it can wait longer than it should, and an interrupted run can leave files you did not ask for. Delete the pin's folder and run `path` again if a tree looks wrong.
- **A read outside the project may prompt.** The unpacked tree is in your cache, not in the repository. In Claude Code's default permission mode a `Read` of it can ask you first. Allow the folder, or let the agent print the file with `moai pstack show`.
- **`moai skill status` does not tell you** that the rule is now `pstack` and `moai-pstack` is not planted. Run `moai skill install` after you change the rule.
- **`--without moai-pstack` does not last.** It removes the skill, and the next `moai skill install` under the `pstack` rule plants it again. To drop it for good, set the rule to `default` and run `moai skill install --without moai-pstack` once; a plain install under `default` keeps a skill that is already planted.
- **Some upstream scripts need tools moai does not carry.** The statechart renderer and the PR watcher run on Node or Bun. Install them if you use those steps.

## Updating

The pin moves only when someone moves it, by hand. A maintainer runs `python3 scripts/sync-pstack.py <commit>`, then `cargo test`; the steps are in `CONTRIBUTING.md` under "Updating pstack". As a user you get a new pin with a new moai: run `moai update`, then `moai skill install`.

## License

pstack is MIT licensed, Copyright (c) 2026 Lauren Tan. The three `cursor-team-kit` skills are MIT licensed, Copyright (c) 2026 Cursor. moai carries both texts, with each license file, inside its binary. `moai pstack` prints the two copyright lines, and the files are in the repository under `vendor/cursor-plugins/`.
