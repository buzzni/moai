# One pull request under the pstack rule

The supervisor sent you one member issue, not an epic, because `moai split --json` says
`pstack`. You carry that one change from its branch to its landing. Read
`references/worker.md` beside this file first: its rules hold unless a step below
replaces them — "Stay in the root", the tracker you edit is the root's (4-1), tmux tests
(4-2), files the work beside you holds (4-3), the model line (9-1), `Next:` (11) and
the report (12). The steps below replace its 1–3 and 5–10. `<unit>` is your member and
`<epic>` its epic.

The message carries `Base branch:` and `Stacked on:`. With `Stacked on: none` you branch
from the base branch and land on it. With `Stacked on: <parent>` you branch from the
parent's branch, `worktree-<parent>`, and land after the parent.

**Sent again.** A unit that stopped on `waiting:` comes back with the same lines, plus
`Reviewed by:` after a review. Do not start over. Stopped at step 2, it is still
`in_progress`: go on from step 2. Stopped at step 7, its worktree, commits and
`Verified:` note stand: move it back with `moai -C "<root>" mv <unit> in_progress --from
review` and go on from step 6.

1. Pick it up in the root and read it:

       moai -C "<root>" mv <unit> in_progress --from todo
       moai -C "<root>" show <unit>

   Its body is your bar: `Depends on`, `Files`, `The change`, `What you will see`,
   `Verification` and `Review-gated`. Touch only the files it names. A change outside
   them is a new member of `<epic>` with an `after:` edge, not a quiet widening.
2. Raise your worktree from the branch the message names:

       git -C "<root>" worktree add -b worktree-<unit> "<root>/.worktrees/<unit>" <branch>

   `<branch>` is the base branch, or `worktree-<parent>` when stacked. Stack only on a
   built parent: if the branch is not there yet, or `moai -C "<root>" show <parent>`
   has no `Verified:` note, report `waiting: <parent>` and stop.
3. Build the one change in small commits that each pass the repository's tests, with
   `<unit>` in every subject. Deliver in the order that proves it — the failing test
   first, then the fix.
4. Tick the boxes yourself, with evidence, one note each:

       moai -C "<root>" note <unit> 'Verification: unit — <what ran and its result>'
       moai -C "<root>" note <unit> 'Verification: live — <scenario, pass predicate, what you saw>'
       moai -C "<root>" note <unit> 'Verification: perf — <metric: base value → new value>'

   Write `n/a: <why>` after `perf —` when nothing measurable moves. Tests alone are not
   the live box: drive the real surface (the CLI, the screen, the API) through the
   scenario the body names.
5. Have it verified by an agent that did not write it. Create and pick up the review
   issue (hook rule 3):

       moai -C "<root>" add 'review — <unit>' -t review --parent <unit> -b '<angle>'
       moai -C "<root>" mv <review id> in_progress --from todo

   Fill "The review brief" in `references/worker.md` for this unit's diff alone —
   `git -C "<root>/.worktrees/<unit>" diff <branch>...HEAD` — and raise it as a fresh
   subagent on the `review` model from `moai models --json`. Its answer must start with
   `Model ran:` and its real model name, and end in a verdict: `PASS`, `PASS+NOTES` or
   `FAIL`. Record the verdict on the unit with the head
   it covers and that head's patch id:

       git -C "<root>/.worktrees/<unit>" diff <branch>...HEAD | git patch-id --verbatim
       moai -C "<root>" note <unit> 'Verified: <verdict> <head sha> patch-id <patch id>'

   `--verbatim` keeps whitespace, so a whitespace-only fix changes the id (git older than
   2.39 lacks it: use `--stable` and say so in the note). On `FAIL`, fix it in a separate
   `fix:` commit and verify again with a new subagent.
   A problem the base already has does not block: note it in one line and go on.
   Close the review issue with your decision, as hook rule 3 says.
6. Restack when the parent moves. If `Stacked on:` names a parent whose head changed
   after you branched, move your commits onto it:

       git -C "<root>/.worktrees/<unit>" rebase --onto worktree-<parent> <old parent head>

   Take the patch id again. The same id keeps the verdict; a different id needs one new
   verifier (5) before the unit lands.
7. Land bottom-up. A stacked unit lands only after its parent has landed on the base
   branch; then restack it onto the base branch (6, with the base branch in place of
   the parent) and land it.
   - **When the repository lands work through pull requests** — `gh repo view` resolves
     it and the person lands work that way — push the branch and open a pull request
     against its base, ready for review, never a draft. A stacked unit's pull request
     targets `worktree-<parent>` until the parent lands, then the base branch. Move the
     unit to `review` (`moai -C "<root>" mv <unit> review --from in_progress`). Landing
     is the person's, and a review-gated unit waits for their review.
   - **Otherwise** merge it from the root into the base branch with `--no-ff`, as
     `references/worker.md` step 8 does, then remove the worktree and branch as its
     step 9 does. A stacked unit first checks that its parent landed:
     `moai -C "<root>" show <parent> --json` says `done`. Until then its branch carries
     the parent's commits, and merging it would land them unverified — move the unit
     to `review`, note `Next: land after <parent>`, report `waiting: <parent>` and stop.
     A review-gated unit lands only after the person reviewed it, and the message says
     so with a `Reviewed by:` line. Without it, move the unit to `review`, note
     `Next: land after the person reviews worktree-<unit>`, report `waiting: review`
     and stop.
8. Close only what landed on the base branch — `moai -C "<root>" mv <unit> done` — never
   a unit whose pull request is still open. Then write the model line (9-1 — a subagent
   worker skips it and names its model in the report) and `Next:` (11), and report (12): the unit, its `Verified:` line, and the merge hash or the pull
   request.
