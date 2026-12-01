# A round under the pstack rule

Read this when `moai split --json` says `"rule": "pstack"`. The round in `SKILL.md`
stands — reclaim, pick, raise, send, check — with these changes.

- **Resolve `<pstack>` once, at the head of the round.** Run `moai pstack path` and keep
  the absolute folder it prints. Every `<pstack>` below is that path, written absolute in
  each message: a subagent worker's Bash returns to the root on each call, so a relative
  path would not resolve there. Upstream is the procedure — `moai pstack show <name>`
  prints a playbook (`autopilot-stack`, `shipping`, `babysit`, `opening-a-pr`), and
  `moai pstack show docs/harness/moai.md` is the adapter that maps its words to moai.
  Where this file and upstream differ, upstream wins, except where the adapter's Divergences name moai's own rule: the landing flow and the verifier's review issue below.
- **Read the forge.** `moai split --json` says `forge`: `local` or `github`. A missing
  value means `local`. It is the repository's choice, so never guess it from `gh`.
- **The unit is a member issue, not an epic** — Autopilot-stack's PR, one per owner (Autopilot-full step 2). You
  send one worker per member. The epic is the program and closes with its last member.
  Measure each member alone; a member is not lifted by its siblings.
- **Models are pstack's roles.** Under pstack `moai models --json` gives pstack's roles, each
  with a `model` and an `effort`, not 2-1's roles, and the defaults line in SKILL.md does not
  stand. In 2-1 raise each worker on the role of the playbook its unit will run: `bug-fix`
  for a bug, `perf-issue` for a performance problem, `hillclimb` for a metric to climb, else
  `feature-refactoring`. A member that only touches the wiki or the CHANGELOG, and the
  planner in 2-2, take `judgment-prose`. Raise one effort step, up to `xhigh`, for the hardest
  or subtlest unit, as pstack does for the hardest work. A `Model: raise to complex` answer
  gets a new worker on the same role one effort step up; at `xhigh` or above the effort
  stays, so send it again only with a stronger `model` the person has written, else let the
  worker carry on and say so. The message's `Subagents:` line
  names `swarm-workers` for mechanical pieces and the verifier, `judgment-prose` for judgment
  and prose, and the unit's own role for code. Send no Codex worker under pstack: its steps
  have no pstack verifier and read `review_grade`, which pstack's table does not have. Send
  that unit to a subagent or session worker.
- **Unfold for pstack.** When you unfold a backlog (2-2), add two lines under `Writing:`
  in the unfolding brief — `Split: pstack` and `Read <split reference> and split by it.`,
  where `<split reference>` is the absolute path of the `moai` skill's
  `references/split-pstack.md`. Members then come back as pull requests in landing
  order, with `after:` lines for the dependency graph.
- **Pick from `moai ready --json`.** A `ready` row is an independent unit: send it with
  `Base branch:` the base branch you chose for the round and `Stacked on: none`. A
  `stackable` row waits on one picked-up parent: send it with the same `Base branch:`
  and `Stacked on: <on>` once the parent has a `Verified:` note with `PASS` or `PASS+NOTES` — before that its
  branch holds nothing to build on. The child is then built while the parent waits to
  land. A row that is in neither list is not sent. This is Autopilot-stack step 2: stack
  a PR only when it builds on another PR — and, as moai's own rule, on exactly one parent. Any other unit runs off
  the base branch (Autopilot-full step 3).
- **Fan out across seams.** Units whose bodies name the same files do not run side by
  side; hold one back for the next round, as you do for backlog.
- **The message** is message 3 with its first line replaced by three lines, and one line
  added right after `Base branch:`:

      Read <pstack>/skills/poteto-mode/worker.md before anything else.
      You are handed issue <id> — <title> — under the pstack rule. Read <worker steps> and follow it.
      Read <pstack>/docs/harness/moai.md.
      Stacked on: <parent id | none>

  The first line is upstream's non-negotiable for any agent you start, word for word,
  with `<pstack>` the absolute folder from the head of the round. The second line is
  moai's: `<worker steps>` is the absolute path of `references/worker-pstack.md` beside
  this file. The third names the adapter. The worker reads `forge` itself with
  `moai split --json`; the message does not carry it. Any other agent you start under
  this rule (an unfolding subagent, a reclaim check) opens with the same first line.
- **Check the report** (5) against the unit — Shipping step 1: a verdict counts only
  from an agent that did not write the code, and green CI is not one. The report must
  carry a `Verified:` note with `PASS` or `PASS+NOTES` whose patch id matches the head that landed (Shipping step 3),
  and either the merge on the base branch or an open pull request with the unit in
  `review`. When that note was carried, `carried from <head> — wording only: <files>`,
  check the carry too: hold the patch at `<head>` against the one that landed, not the two
  heads, since a base merge or a restack between them brings in other work. Take each from
  where it left its parent — after a local landing, `git diff <landing merge>^1...<head>`
  against `git diff <landing merge>^1 <landing merge>`; for an open pull request,
  `git diff <its base>...<head>` against `git diff <its base>...<its head>`. Every file
  whose hunks differ must be in `<files>` and changed in wording alone, and `<head>` must
  carry a `Verified:` note of its own that was not carried — the head a verifier ran. A `waiting: <parent>` report means the parent was not verified, or had not
  landed, yet; send the unit again after the parent's worker reports. A `waiting: review`
  report is a review-gated unit ready to land: show the person
  `git diff <base branch>...worktree-<id>` and ask. On a yes, send it again with
  `Reviewed by: <who said yes>` right after `Stacked on:`.
- **Land bottom-up** — Shipping steps 2–4: only the contiguous verified run from the
  bottom lands, one unit at a time. A child never lands before its parent. When a parent
  lands, tell the worker holding its child to restack onto the base branch, or send the
  child again if that worker has finished. This flow sits between Autopilot-full (owners
  merge, never stacked) and Autopilot-stack (stop at verified, do not merge): with forge
  `local` the worker lands a verified unit after its parent has, and a review-gated unit
  waits for the person; with `github` the PRs are opened ready and left for the person to
  land. The adapter's Divergences names the same place.
- **Babysit runs under forge `github` only.** The worker babysits its own PR — conflicts,
  then threads, then CI, and it never rebases to resolve (`moai pstack show babysit`).
  Under `local` there is no PR, so Babysit is skipped: the worker merges the base into its
  worktree, resolves a conflict there and carries the verdict as its step 6 says.
- **Send a stalled unit; do not work it.** When you take over a unit whose session died,
  or the person says "carry on", do not hold it and work it yourself. Send it to a worker
  with the message above, not step 0's stalled-work lines; the worker resumes it as
  **Sent again.** in `references/worker-pstack.md` describes. A unit you hold
  confines your new rows to its epic (hook rule 1), and that blocks replanning across
  epics.
- **A file git ignores is yours to edit in the root.** While workers hold units the hook
  reads their picks as yours and sends your root writes to their worktrees (hook rule 2).
  Under this rule a file git ignores — a `.gitignore`d `CLAUDE.md`, a local notes folder —
  is let through, since no worktree carries it. A tracked file still goes through a unit.
- **No epic-end review.** Each unit was verified by an agent that did not write it.
