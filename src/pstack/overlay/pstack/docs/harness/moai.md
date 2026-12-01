# pstack in moai

Read this once per session, after `claude-code.md`. Where the two differ, this file wins. Where the repository's `CLAUDE.md` or `AGENTS.md` states a rule explicitly, the repository wins. `<pstack>` is the path `moai pstack path` prints. This file is moai's addition to the carried pstack text. It changes none of that text.

A row here covers only what moai changes. A Cursor name with no row here keeps the row `claude-code.md` gives it. The tables below put the Cursor name on the left, with the same words as `claude-code.md`, and the moai answer on the right.

State lives in moai. The tracker (`moai`, backed by `.moai/issues.jsonl`) holds what pstack keeps in a todolist, a plan file, a decision log, and a PR. Never use `TodoWrite` or a markdown TODO list in a repository that has an `AGENTS.md` moai block.

## Tools

| Cursor | moai |
| --- | --- |
| `AskQuestion` | `AskUserQuestion` stays for the three things you ask: before you pick up a row that is someone else's or nobody's (hook rule 5), a plan before it becomes an epic (`/moai-plan`), and the questions of `setup-pstack` (budget, roles, offers), a skill the person started to be asked. Everything else you can undo, so choose, then say what you chose and why. What cannot be undone stops, as the stop rule in Tracker says, with or without `Person: away`. When the message that started you says `Person: away`, ask nothing: choose by your own recommendation and leave a `Decided alone:` note (see Tracker). |
| Open a todolist, or copy steps into the todolist tool | A `Playbook:` note on the issue you hold. See Tracker. Never `TodoWrite`. |
| Run another pstack skill (`/name` or "the **name** skill") | `Read` `<pstack>/skills/<name>/SKILL.md` and follow it, or print it with `moai pstack show <name>`. When you tell the user to type one, do not write `/pstack:<name>`. Write `moai pstack show <name>`. The one command the user types is `/moai-pstack`, which stands where `/poteto-mode` stands. |

## Subagent fields

| Cursor | moai |
| --- | --- |
| `poteto-agent`, `comment-sicko` | No plugin installs these agent types in moai, so the file is read as text. `poteto-agent` runs as `subagent_type: "general-purpose"` and its kickoff starts with these three lines, in this order. `Read <pstack>/skills/poteto-mode/worker.md before anything else.` then `Read <pstack>/agents/poteto-agent.md and act as it.` then `Read <pstack>/docs/harness/moai.md.` The rest is the goal, the task, and `<pstack>/skills/poteto-mode/SKILL.md` as an absolute path, as poteto-mode asks. `comment-sicko` edits comments and reports what it deleted, so it is not read-only: it runs as `subagent_type: "general-purpose"`, never `Explore`, and its kickoff starts with the same first line, `Read <pstack>/skills/poteto-mode/worker.md before anything else.`, then `Read <pstack>/agents/comment-sicko.md and act as it.`, then the scope. Every agent you start gets that first line, as poteto-mode says. Pass `model` and `effort` from the Models table. |
| The `model:` line in `poteto-agent`'s file | It holds a Cursor slug and is never read as configuration, because the file is read as text. Pass `model` and `effort` on every `Agent` call, mapped with the Models table. |
| `cloud_base_branch: <b>` | Raise the worker's worktree from `<b>`: `git -C <root> worktree add -b worktree-<id> <root>/.worktrees/<id> <b>`. Do not tell it to check `<b>` out in its own worktree, which would move it off `worktree-<id>`. |
| `environment: "cloud"` | A worktree at `<root>/.worktrees/<id>`, which the brief names by absolute path with its branch `worktree-<id>`. Do not pass `isolation`. Name the branch or commit the worker starts from. A worker that only reads or measures needs no worktree. |

## Models

moai's `[models]` table wins. `moai models --json` gives the roles `plan`, `develop`, `complex`, `review`, `docs`, `bulk`, and `codex`, and the levels `effort`, `effort_complex`, `effort_plan`, `review_grade`, and `review_raise`. Read it before each fan-out, because the person edits it by hand and the values change between runs. Pass a role's model as `model` and its level as `effort`. `model` takes only `opus`, `sonnet`, `haiku`, and `fable`. A value the `Agent` tool rejects, such as the `codex` role's, is never passed again. Fall back to the session model and say so.

Under pstack, a key that neither the person nor the repository set takes pstack's own default, and `moai models` marks it `pstack`. That default is upstream's: `plan`, `develop`, `complex`, `review`, `docs`, and `bulk` are `opus`, `effort`, `effort_complex`, and `effort_plan` are `xhigh`, and `review_grade` is `high`, which already holds the step down for judgment and matches the verifier's `opus` at `high`. `codex` and `review_raise` have no pstack counterpart and keep moai's defaults. A key the person wrote wins, then the repository's, then pstack's. `[models]` in the user config applies to every repository, including those on the default rule, so a value written there for pstack changes them too.

pstack's role names below are the left column. Each is a line in the rule `setup-pstack` writes, so each has a row.

| pstack role | moai |
| --- | --- |
| `feature, refactoring` | Role `develop` at `effort`. When the unit's difficulty is `high`, role `complex` at `effort_complex`. |
| `bug-fix` | The same as `feature, refactoring`. |
| `perf-issue` | The same as `feature, refactoring`. |
| `hillclimb` | The same as `feature, refactoring`. |
| `judgment and prose` | Judgment (a review, a ruling, a design call) is role `review` at `review_grade`. Prose (docs, a PR body, a commit message) is role `docs` at `effort`. Planning is role `plan` at `effort_plan`. |
| `swarm workers` | Trivial mechanical edits are role `bulk` at `effort`. `effort` is shared with `develop` and `docs`, so while it is pstack's `xhigh`, run `bulk` one step lower, at upstream's `high`, before the lowering for routine work. A swarm worker that writes code, or verifies it, runs as the job's own role instead: `develop`, `complex`, or `review`, because `bulk` may be a small model that must not write code. |
| `arena runners` | moai has no such role. Keep pstack's default, mapped as `claude-code.md` maps it: `fable` at `high`, `opus` at `high`, and no `model` for the Gemini seat, saying so. |
| `arena cross-judge pool` | moai has no such role. Keep pstack's default, mapped the same way. |
| `interrogate reviewers` | moai has no such role. Keep pstack's default, mapped the same way. |
| Verification | Role `review` at `review_grade`, not `swarm workers`. The verifier must not have written the code, and writes none. |

- A `[models]` value of `fable` counts as the person naming Fable, so the Fable exception in poteto-mode is met.
- pstack's raise or lower for the job still applies on top of the level `[models]` gives: one step up for the hardest work, one step down for judgment, two or more steps down for routine work. Planning keeps `effort_plan` and is not lowered as judgment, because `/moai-plan` takes `opus` only at `xhigh` or `max`. It stays within `low` to `xhigh`. It does not apply to `review`: `review_grade` is used as `[models]` gives it, and `review_raise` alone may raise it. `max` runs only where `[models]` says it. If the `Agent` tool rejects `max`, use `xhigh` and say so.
- `inherit-parent` and `auto` mean the parent model, as in `claude-code.md`. moai writes neither: a role with no value in `[models]` has the default `moai models` shows for it.

| Cursor | moai |
| --- | --- |
| The `pstack-models.mdc` rule, `~/.cursor/rules/pstack-models.mdc` | There is no rule file. `[models]` in moai's config is the rule, and `moai models` prints it. The file is the `path` of `moai models --json`, and `repo_path` is the repository's own recommendation. If a role has no value, use the value `moai models` shows for it. |
| A role value `<model> <effort>`, such as `opus high` | A role from `moai models --json`: its model, and its level key as above. |

## setup-pstack

`setup-pstack` does not write `~/.claude/rules/pstack-models.md` in moai. Follow its steps with these changes.

- Detect. Run `moai models` and show its table with where each value came from. The detected models are still the `model` values the `Agent` tool lists.
- Budget. Say what each label writes, then ask for `large`, `medium`, or `small`, unless the message says `Person: away`. Then ask nothing and leave the current values. The ladder is `xhigh`, `high`, `medium`, `low`. It starts from pstack's default of each key, as in Models: `effort`, `effort_complex`, and `effort_plan` are `xhigh`, and `review_grade` is `high`. `large` removes the four keys from `[models]`, so pstack's defaults stand only where the rule is pstack. `medium` lowers each one step and `small` lowers each two, and a value at the bottom stays there. They write `effort_plan` only while `plan` is not `opus`: `/moai-plan` takes `opus` only at `xhigh` or `max`, so with `plan` on `opus` it stays out. `medium` and `small` write the user config, which every repository reads, so say that default-rule repositories get the same levels. Show the current and the new values side by side, as step 3(c) does, before you write. moai has nowhere to record the budget, so a re-run asks again.
- Write. Edit the `[models]` table of the file at `path` in `moai models --json`, by hand, because `moai models` only reads. The four level keys take the budget's values on every run, or are removed for `large`, so a second run with another budget changes them. Keep every model key, every other table, and every other line of the file. Never write a file under `~/.claude/rules/`.
- Roles (step 3(c)). Show each pstack role with the moai key it writes, as the Models table gives it: `feature, refactoring`, `bug-fix`, `perf-issue` and `hillclimb` to `develop` (and `complex` for `high` difficulty); `judgment and prose` to `review` for judgment, `docs` for prose, and `plan` for planning; `swarm workers` to `bulk`. A role changed here is written to that key's model in `[models]`. The model takes only `opus`, `sonnet`, `haiku` and `fable`, and the level keys come from the budget, so a change of model never writes a level. The panel roles (`arena runners`, `arena cross-judge pool`, `interrogate reviewers`) have no moai key. Show them as pstack's defaults, mapped as the Models table says, and write nothing for them, because a panel list cannot live in `[models]`.
- Offers. Steps 7 and 8, the verification skill and the formal verification skill, stand as written. Offer once each and move on after a no. A role changed in step 3(c) is written to its matching moai key. The three panel roles have no moai key, so they keep pstack's defaults. moai writes neither `inherit-parent` nor `auto`: to drop a role to its default, leave its key out.

## Paths

| Cursor | moai |
| --- | --- |
| `.cursor/rules/*.mdc`, always-applied rules | `CLAUDE.md`, or `AGENTS.md` when no `CLAUDE.md` exists, as `claude-code.md` says. The model rule is the exception: it is `[models]`, as in Models. |
| `https://github.com/cursor/plugins/blob/main/pstack/<path>` | `<pstack>/<path>` when that file exists. A file moai does not carry, such as a statechart script or a picture, comes from `moai pstack path <path>`, which fetches it into the cache and prints where it landed. If it cannot, write the `Skipped in moai:` line for the step that needs it. Give the user the URL when they need a link. |
| `/deslop`, `control-ui`, `control-cli` from the `cursor-team-kit` plugin | `Read` `<pstack>/../cursor-team-kit/skills/<name>/SKILL.md` and follow it, with `<name>` as `deslop`, `control-ui`, or `control-cli`. |

## Cursor-only features

moai has no Cursor Automations, Bugbot, Cursor cloud agents, or built-in PR tool. When a step needs one, put one line in your reply, `Skipped in moai: <step>. <reason>.`, then go on, as `claude-code.md` says with `Skipped in Claude Code:`.

| Cursor | moai |
| --- | --- |
| Cursor Automations: routines, `update_state` routine calls, `api2.cursor.sh/automations` webhooks, routine wakes, and `SendToUser` secret requests | Skip with the `Skipped in moai:` line. |
| Bugbot | With forge `github`, Bugbot comments are ordinary review threads, so triage them with `gh`, and skip a step that starts, waits for, or configures Bugbot when the PR has no Bugbot check or comment. With forge `local` there is no PR and no thread: skip the step with `Skipped in moai: <step>. forge is local.` |
| Cursor cloud agents | `environment: "cloud"` maps to a worktree, as in Subagent fields. Skip a step that needs the cloud agent itself, with the `Skipped in moai:` line. |
| A built-in PR tool | With forge `github`, use `gh pr create` as the step says, and write no line. With forge `local`, see Forge: the branch is the PR. |

## Tracker

State lives in moai. Hold an issue before you change the repository (hook rule 2). A playbook run is carried on the issue you hold. A read-only investigation with no held issue keeps its list in the reply, as `claude-code.md` allows.

| pstack | moai |
| --- | --- |
| The todolist, and each playbook's steps | One note on the held issue, `moai note <id> '<text>'`. Its first line is `Playbook: <title>`. Under it, one line per step, `- [ ] <step>`. To tick, write a new `Playbook:` note with the list as it stands, `- [x]` for done. The newest `Playbook:` note is the state. The Feature playbook's four throughput items, `n/a:` ones included, go in the same note. |
| The plan file (Multi-phase plan) | An epic, and under it one member per PR in landing order with `after:` lines for the dependency graph. `/moai-plan` writes it, and the `moai` skill's `references/split-pstack.md` says how to cut it. "The plan path" is the epic id. |
| A PR, a PR id, a PR number | A member issue stands for the PR, and its code is the branch `worktree-<id>`, placed at `.worktrees/<id>`. "PR id" is the member id, and a "unit" is the same member. Landing it is the Forge section. |
| The decision log: the TSV, `scripts/log.sh`, `decisions.tsv` | A note on the issue you hold, one per row, in this shape. |
| A verdict `PASS`, `PASS+NOTES`, or `FAIL` posted on the PR | A note on the unit, `Verified: <verdict> <head sha> patch-id <id>`. The verifier is a fresh subagent on the `review` model that did not write the code. It runs the change at the head as a user would and writes no code. See `references/worker-pstack.md` of the supervise skill. |
| "The root agent's store", "assume the VM dies", and the resume note of Pause safely | Notes on the issue, and `Next: <what comes next>` for the first action on resume. Do not write `/tmp/<slug>-resume.md`. |
| Session pickup's prior trail, a local transcript under `agent-transcripts/`, a cloud-agent URL, or a pushed branch | Read the issue first: its notes (`Playbook:`, `Decision:`, `Verified:`, `Next:`), its `Place`, and its commits. Then the transcript, the branch, or the URL as before. |
| The operator | The person. |

A decision row is one note, with the phase, the decision, the reason, the evidence, and the result in that order. A cell is one line. A newline or a `|` inside a cell becomes a space.

```
moai note <id> 'Decision: <phase> | <decision> | <why> | <evidence> | <result>'
```

The `start` row has the same shape. Its phase is `start`. Its decision names the span of earlier notes this run did not write, and its evidence names this run. The note carries its own timestamp, so there is no `ts` cell. Everything else in show-me-your-work stands, including the audit. The cross-model review stands as far as the `Agent` tool reaches: it reaches Claude models only, so use the `review` role and say that no other vendor was reachable. Never start another agent program for review (`AGENTS.md`).

When the message that started you says `Person: away`, the person is asleep and has delegated. Upstream's worker rule says never to call a tool that shows a person a question, and this is the same side of it. Decide by your own recommendation, then leave a note on the issue.

```
moai note <id> 'Decided alone: <what you chose> — <why>, and what the other way was'
```

Stop only for what cannot be undone: deleting data, rewriting history someone else has, a release, or anything outside the repository. This is upstream `worker.md`'s list (a deploy, deleted data, a force-push to a shared branch, a message to someone outside the run) in moai's words. Upstream's Autonomy section lets other external actions proceed, such as team chat or ticket updates. In moai, anything outside the repository that you cannot undo waits.

## Forge

`moai split --json` reports `forge`, which is `local` or `github`. It is moai's answer to the "resolve the forge" step of Shipping and Babysit, and the repository's choice, so do not guess it. A missing value means `local`. The repository's choice also changes who lands: see Divergences.

**`local`.** The PR is the member's branch.

| pstack | moai |
| --- | --- |
| Opening a PR | Small commits on `worktree-<id>`, each with the issue id in its subject, or in a `Refs: <id>` trailer where the repository states its own subject form. Write the title and the body once, as one note on the unit: the first line `PR: type(scope): subject`, then the `##` headings of Opening a PR, in order, 40 lines at most. |
| Landing it | Land only code that was tested on the base it lands on. First merge the base branch into the unit's own worktree (`git -C <root>/.worktrees/<id> merge <base branch> -m "<subject>"`, a subject in the repository's form, since git's own names the branch and with it the id), resolve conflicts there, and run the repository's own test command there, never in the shared root. Take the patch id again (`git diff <base branch>...HEAD | git patch-id --verbatim`). The same id keeps the unit's `Verified:` note, and a change in wording only carries it (Shipping step 3, Autopilot-full step 4). Anything else, as a conflict resolution, needs one new verifier on the `review` model and its own `Verified:` note before the merge. `worker-pstack.md` step 6 of the supervise skill says how to carry it. Then, in the base branch's checkout, merge in one call, never with `--no-commit`: `git merge --no-ff worktree-<id> -m "<type(scope): subject> (<id>)"`. Where the repository states its own merge subject, use it. Never squash. |
| CI, `watch-pr`, `gh`, Bugbot, `--auto`, retargeting a PR | `Skipped in moai: <step>. forge is local.` Run the repository's own test command at the head where a step waits on CI. |
| Babysit | There is no PR, so Babysit is skipped: `Skipped in moai: Babysit. forge is local.` Its rule stands for whoever watches another unit's branch, such as the supervisor's check or another worker. `git merge-tree --write-tree <base> <branch>` says whether the merge would conflict. Where it would, that is the one blocker you report rather than resolve: say which branch needs the base merged and stop. Never rebase, retarget, or force-push, and watching never authorizes merging. Resolving it is the unit's owner's, and the owner's path is Landing it: merge the base branch into the unit's own worktree, resolve the conflict there, test, and take the patch id again. |
| Shipping: land the contiguous verified run from the bottom | The same walk, with `--no-ff` merges in place of `gh pr merge`. Read the result back with `git log --first-parent -1 <base>` and `moai show <id>`, in place of `gh pr view`. |

**`github`.** The steps stand as upstream wrote them, with `gh`. Open the PR ready for review, never a draft. A squash merge carries a `Refs: <id>` trailer, as `AGENTS.md` asks. Move the unit to `review` while its PR is open. Close it only after it landed.

## Repository rules

These come from the repository's `AGENTS.md` block, which moai writes. Where this repository's own `CLAUDE.md` says more, it wins too.

- The issue id goes in every commit subject, or in a `Refs: <id>` trailer where the repository states its own subject form. A commit that holds only a pickup or a close starts `chore(tracker):`.
- A review or a verification is an issue first (hook rule 3). Before you spawn a verifier, an `interrogate` reviewer, or any agent that reviews a change, run `moai add 'review — <what>' -t review --parent <id> -b '<angle>'` and pick it up. Record the reviewer's words apart from your decision. Close it with `-m '<decision>'`.
- A row that is someone else's or nobody's is asked about before you take it (hook rule 5). On yes, `moai mv <id> in_progress --from todo --take -m '<who said yes>'`. With `Person: away`, take one only on a yes the message carries.
- New issues stay inside what you picked up (hook rule 1): the same epic, or under the issue. Later work goes to `moai backlog add`. A fix a playbook calls out of band, such as in Autonomous run, is a new member of the same epic.
- A test that uses tmux, such as `control-cli`, starts its own server: `env -u TMUX tmux -L <unique name> …`. Never kill the person's tmux server (hook rule 4). Under cmux the shim drops `-L` and `-S`, so use a real tmux by absolute path: `env -u TMUX <real tmux> -L <unique name> …`.
- Work in a worktree by its absolute path. Do not enter it: use `git -C <root>/.worktrees/<id> …` or `cd <root>/.worktrees/<id> && …` for each call.
- The Worktree and simulator cleanup playbook never removes a worktree that a `moai` row names as its `Place`. `moai show <id>` prints it. Treat such a worktree as in use.

## Runtime

- A step that needs `bun`, `node`, or `deno` when none is installed gets `Skipped in moai: <step>. <runtime> is not installed.` `watch-pr` and `bootstrap.ts` need bun. The statechart scripts need node.
- `/loop` is Claude Code's `/loop`. Where a playbook waits on an event, a watcher subagent still wakes you. When the event is a note on an issue, such as a worker's `Verified:` or `Next:`, `moai watch <id> --heads <heads>` waits for it and only reads. A note that already exists returns at once, so pass `--since` with the time you started waiting on the first call, and `--cursor` from the answer on the next.

## Divergences

Every place moai differs from pstack, and why. The first column says where, the last says whose call it was.

| Where | pstack | moai | Why |
| --- | --- | --- | --- |
| Steps and checklists | A todolist | A `Playbook:` note | Person's decision: todolist becomes issue notes; repository rule: `AGENTS.md` bans `TodoWrite` |
| Multi-phase plan | A plan file; then it stops | An epic with members and `after:`; shown and confirmed before it is created | Person's decision: the plan file becomes an epic; repository rule: `AGENTS.md` fork 3 asks before an epic is made |
| Decision log | A TSV at `decisions.tsv`, with `ts` | A `Decision:` note, no `ts` | Person's decision: the decision log becomes notes; the journal stamps the time |
| Verifier | A Cursor cloud agent on the `swarm workers` model | A fresh subagent on the `review` model, behind a review issue. It runs the change as Shipping step 1 says and writes no code; it is not the epic-end `/code-review --fix` | Person's decision: `[models]` wins; hook rule 3 |
| PR | A GitHub PR | Forge `local`: a branch merged with `--no-ff`; `github`: as upstream | Person's decision: forge is a setting |
| Autopilot-full, step 3 | Owners run "never stacked" | A unit that builds on exactly one parent stacks on its branch; any other unit runs off the base branch | moai has no cloud agents; the supervise skill's flow, dependencies drawn with `after:` |
| Autopilot-stack, step 1 | Stop at verified; do not merge | With forge `local`, the worker lands a verified unit after its parent has landed, bottom-up, unless it is review-gated, which waits for the person. With `github`, PRs are opened ready and left for the person to land. | moai sits between Autopilot-full and Autopilot-stack here; the supervise skill's flow. |
| Opening a PR | "Rebase into small, landable commits" | Commit small as you build. A rebase happens only to restack a unit onto its moved parent or the base | moai's landing flow: `--no-ff` merges, no squash, no history rewrite (the supervise skill) |
| Stop list for actions outside the repository | `worker.md` stops only for a deploy, deleted data, a force-push to a shared branch, or a message to someone outside the run. The Autonomy section says external actions such as team chat, ticket updates, and kicking off evals proceed without asking, and pauses for irreversible writes | One list for both, as the Tracker section words it: anything outside the repository that you cannot undo waits, which includes a deploy, deleted data, rewriting history someone else has, a release, a force-push to a shared branch, and a message to someone outside the run. Team chat and ticket updates that go to other people wait too. Reversible work proceeds | Repository rule: a stop must be one list the worker can read, and `Person: away` does not lift it |
| Feature and Refactoring, the commit step | "Rebase into small, ordered commits" (Feature) and "Rebase into small ordered commits" (Refactoring) | Build the commits small and ordered as you go, each passing the tests, with the issue id in its subject, or in a `Refs: <id>` trailer where the repository states its own subject form. Do not rebase to reorder them after the fact. A rebase happens only to restack a unit onto its moved parent or the base. The order of the commits is kept and nothing squashed, as in the Opening a PR row | moai's landing flow: `--no-ff` merges, no squash, no history rewrite (the supervise skill) |
| Models | pstack's roles and `pstack-models.mdc` | moai's roles from `[models]`; a key it leaves out takes pstack's default | Person's decision: `[models]` wins |
| `setup-pstack` | Writes a rule file | Hand-edits `[models]`; the budget labels are told as the moai levels they write, starting from pstack's defaults as Models gives them. `large` removes the level keys instead of writing them, and `effort_plan` is left out while `plan` is `opus` | Person's decision: `[models]` wins; the user config is read by every repository, and `/moai-plan` takes `opus` only at `xhigh` or `max` |
| `arena`, `interrogate` panels | Roles in the rule file | pstack's defaults, since moai has no such roles | moai has no such role |
| `AskQuestion` | Ask when stuck on a product call; several playbooks ask the person at a step | Ask only for rule 5, a plan, and `setup-pstack`'s own questions (budget, roles, offers). Elsewhere choose and say so | Repository rule: no approval gate; `AGENTS.md` |
| Entry | `/poteto-mode`, `/pstack:<name>` | `/moai-pstack`, `moai pstack show <name>` | moai carries the text in its binary; the plugin is not installed |
| Subagent isolation | `isolation: "worktree"`, cloud environments | A worktree by absolute path; no `isolation` | Repository rule: workers do not enter a worktree |
| Files moai does not carry | Read from the plugin folder | `moai pstack path <path>`, else `Skipped in moai:` | moai carries the text and fetches the heavy files on first use |
| Worktree cleanup | Prunes by size, age, and merge state | Keeps any worktree a moai row names as `Place` | Repository rule: the tracker knows what is in use |
| Kickoff of `poteto-agent` | One fixed first line, then the goal, the task and the router's path; the plugin installs the agent type | Three lines, the third `Read <pstack>/docs/harness/moai.md.`, and the router's absolute path | moai installs no agent type, so the agent file is read as text; it must also read this adapter |
| `comment-sicko` | `readonly` is not stated; it edits comments | `general-purpose` with the worker.md first line, never `Explore` | The agent deletes comments, so a read-only type would stop `no-comments` |
| Fable exception | Fable runs only when the user named it for this task | A `[models]` role set to `fable` counts as named; a `plan` role the person left out is `opus`, as upstream's default is | Person's decision: `[models]` wins |
| Verifier setup | The verifier is spawned | A review issue exists first (hook rule 3) | Repository rule: hook rule 3 |
| Forge | `gh`, or `origin pr` when Origin's CLI resolves the repository | `gh` only; forge `local` needs neither | Not carried: moai's forge setting has two values |
| Autopilot-full, steps 2 and 5 | An owner rebases its PR onto current trunk and pushes with `--force-with-lease` | With forge `local`, no rebase: the base is merged into the unit's worktree and tested there (Forge). A rebase only restacks a unit onto its moved parent or onto the base after the parent landed (`worker-pstack.md`). With `github` the steps stand as upstream wrote them, except that the person lands (see the Autopilot-stack row) | moai's landing flow: `--no-ff` merges, no squash, no history rewrite (the supervise skill); a repository may state the same in its own `CLAUDE.md` |
| Bugbot | Skip a step only when the PR has no Bugbot check or comment | With forge `local`, skip the step | No PR exists to carry a Bugbot check |
| Resume note and the root agent's store | A file under `/tmp` and the store named in the system prompt | `Next:` and other notes on the issue | Person's decision: state lives in moai |
| Plan under `Person: away` | The plan is written and handed back | The plan is shown and confirmed; with `Person: away`, the supervisor's delegated approval stands for it | Repository rule: `AGENTS.md` fork 3; the delegation is the person's |
| Missing model rule | poteto-mode tells the user once per session to rerun `/setup-pstack` | No such notice: moai has no rule file, and `moai models` always answers | Person's decision: `[models]` wins |
| Cross-model review of a decision trail | A subagent on another vendor's model | The `review` role; no other vendor is reachable from the `Agent` tool | Repository rule: `AGENTS.md` never starts another agent program for review |
| Effort for `review` | Raise or lower one step for the job | `review_grade` as `moai models` gives it, whose pstack default `high` already holds the step down for judgment; only `review_raise` moves it | Person's decision: `[models]` wins |
| `max` effort | No role runs above `xhigh` | `max` runs where `[models]` says so | Person's decision: `[models]` wins |
