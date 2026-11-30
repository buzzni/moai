# A round under the pstack rule

Read this when `moai split --json` says `"rule": "pstack"`. The round in `SKILL.md`
stands — reclaim, pick, raise, send, check — with these changes.

- **The unit is a member issue, not an epic.** You send one worker per member. The epic
  is the program and closes with its last member. Measure each member's role and model
  alone in 2-1; a member is not lifted by its siblings.
- **Unfold for pstack.** When you unfold a backlog (2-2), add two lines under `Writing:`
  in the unfolding brief — `Split: pstack` and `Read <split reference> and split by it.`,
  where `<split reference>` is the absolute path of the `moai` skill's
  `references/split-pstack.md`. Members then come back as pull requests in landing
  order, with `after:` lines for the dependency graph.
- **Pick from `moai ready --json`.** A `ready` row is an independent unit: send it with
  `Base branch:` the base branch you chose for the round and `Stacked on: none`. A
  `stackable` row waits on one picked-up parent: send it with the same `Base branch:`
  and `Stacked on: <on>` once the parent has a `Verified:` note — before that its
  branch holds nothing to build on. The child is then built while the parent waits to
  land. A row that is in neither list is not sent.
- **Fan out across seams.** Units whose bodies name the same files do not run side by
  side; hold one back for the next round, as you do for backlog.
- **The message** is message 3 with its first line replaced, and one line added right
  after `Base branch:`:

      You are handed issue <id> — <title> — under the pstack rule. Read <worker steps> and follow it.
      Stacked on: <parent id | none>

  `<worker steps>` is the absolute path of `references/worker-pstack.md` beside this
  file.
- **Check the report** (5) against the unit: a `Verified:` note whose patch id matches
  the head that landed, and either the merge on the base branch or an open pull request
  with the unit in `review`. A `waiting: <parent>` report means the parent was not
  verified, or had not landed, yet; send the unit again after the parent's worker
  reports. A `waiting: review` report is a review-gated unit ready to land: show
  the person `git diff <base branch>...worktree-<id>` and ask. On a yes, send it again
  with `Reviewed by: <who said yes>` right after `Stacked on:`.
- **Land bottom-up.** A child never lands before its parent. When a parent lands, tell
  the worker holding its child to restack onto the base branch, or send the child again
  if that worker has finished.
- **No epic-end review.** Each unit was verified by an agent that did not write it.
