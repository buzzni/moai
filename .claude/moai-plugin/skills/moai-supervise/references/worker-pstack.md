# One pull request under the pstack rule

The supervisor sent you one member issue, not an epic, because `moai split --json` says
`pstack`. You carry that one change from its branch to its landing. Your message opens with
`Read <pstack>/skills/poteto-mode/worker.md before anything else.` — read it, and the
adapter its third line names, `<pstack>/docs/harness/moai.md`, before step 1. `<pstack>`
is that absolute folder. Your Bash returns to the root on each call, so write every
`<pstack>` path absolute. Upstream's rules stand under every step here: the bar in your
message is the whole bar, never call a tool that shows a person a question (choose what
you can undo and leave a `Decided alone:` note, whatever the `Person:` line says), and
stop only for what cannot be undone. Where this file and upstream differ, upstream wins,
except where the adapter's Divergences name moai's own rule: the landing flow in step 7 and
the verifier's review issue in step 5. Then read
`references/worker.md` beside this file: its rules hold unless a step below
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
review` and go on from step 6. A unit taken over from a session that died comes back the
same way but may have stopped at any step: read its notes (`moai -C "<root>" show <unit>`
— the `Playbook:` ticks, `Verification:` and `Verified:`) and its worktree
(`git -C "<root>/.worktrees/<unit>" log <branch>..HEAD` and `status`), and go on from the
first step they do not show done.

A unit sent again: before you go on, record your own pick on a line of its own, never after `&&`:

    moai -C "<root>" mv <unit> <its column> --from <its column>

The pick may still be recorded for the supervisor's id or an ended session's id; this
line records it for this session and moves nothing. If the row's assignee is someone else
or nobody, hook rule 5 refuses it: the supervisor sent it on a yes, so add
`--take -m '<who said yes>'` with the name the message gives. If the message names nobody,
leave the unit and name it in the report.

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
   has no `Verified:` note with `PASS` or `PASS+NOTES`, report `waiting: <parent>` and stop.
3. Route and build. Read the adapters, `<pstack>/docs/harness/claude-code.md` and then
   `moai.md`, and the router, `<pstack>/skills/poteto-mode/SKILL.md`. In the router's
   Playbooks list pick the one playbook that fits this unit — Bug fix, Feature,
   Refactoring, Perf issue, Prototype, Investigation and the rest — and read it with
   `moai pstack show <title in kebab case>`. Opening a PR, Babysit and Shipping are step
   7's, not a route; Multi-phase plan is the plan's. If none fits, or the unit is large
   or cross-cutting, follow the `figure-it-out` skill (`moai pstack show figure-it-out`).
   Copy the playbook's steps onto the unit the way the adapter's Tracker row says, in
   one note whose first line is `Playbook: <title>` and one `- [ ] <step>` line under it
   per step, and tick by writing a new `Playbook:` note with the list as it stands:

       moai -C "<root>" note <unit> 'Playbook: Bug fix
       - [ ] <step>
       - [ ] <step>'

   Never `TodoWrite`. Build by those steps in small commits that each pass the
   repository's tests, with `<unit>` in every subject — unless the repository states its
   own subject form, and then a `Refs: <unit>` trailer carries it. Deliver in the order that proves
   it — the failing test first, then the fix; for a bug that is Bug fix 5, the failing
   repro commit before the fix commit. A playbook step that starts a subagent takes its
   role's `model` and `effort` from `moai models --json`, as the adapter's Models section maps
   the role, and that subagent's kickoff opens with upstream's first line too. The playbook's last step,
   Opening a PR, is step 7 here. With `Person: away` or a long run, keep the adapter's
   `Decision:` notes. The playbook's **Reply:** line is what your report's summary holds.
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

   Raise a fresh subagent on the `swarm-workers` role's `model` and `effort` from `moai models --json`
   with this kickoff, every slot filled. It is Shipping step 1's verifier: it runs the
   change the way a user would and writes no code — not a code review that fixes what it
   finds. `<parent sha>` is the commit the head's patch sits on,
   `git -C "<root>/.worktrees/<unit>" merge-base <branch> HEAD` — not the tip of `<branch>`,
   which may have moved on since you branched.

       Read <pstack>/skills/poteto-mode/worker.md before anything else.
       You verify <unit> — <title> — under the pstack rule. You did not write it: change no file, commit nothing, and leave the worktree and its branch as you found them.
       Read <pstack>/docs/harness/moai.md.
       Worktree: <root>/.worktrees/<unit>, head <head sha>, parent <branch> at <parent sha>
       Bar: the Verification section of moai -C "<root>" show <unit>
       Review issue: <review id>, picked up already
       1. Run the repository's own tests at the head.
       2. Run the change the way a user would, at the head, through the live scenario and its pass predicate. Where the predicate is a change from before, show the parent's side too, from a detached worktree of your own (git -C "<root>" worktree add --detach "<root>/.worktrees/<unit>-parent" <parent sha>), and remove it after.
       3. Take the perf box's metric at the head against its value at <parent sha>, or check its n/a.
       4. Read the diff (git -C "<root>/.worktrees/<unit>" diff <branch>...HEAD) for a bug a user would hit or a doc line it made wrong.
       Hold only for a failing run at this head, a bug a user would hit, or a doc line it made wrong. A problem the parent already has is one line, not a hold.
       Stop anything you started, such as a server or a tmux server of your own, before you answer.
       Answer with the first line Model ran: anthropic/<your real model name>, then what 1-4 showed, and last one verdict: PASS, PASS+NOTES or FAIL.

   Leave its answer on the review issue as its own words — from a file with
   `moai -C "<root>" note <review id> -b -`, summarized past 64KB as `references/worker.md`
   step 10 says — and one line naming the model it ran on, `<model it ran>` being the name
   after `anthropic/` on its first line:

       moai -C "<root>" note <review id> 'model: anthropic/<model it ran> (<effort> — pstack verifier)'

   Record the verdict on the unit with the head it covers and that head's patch id:

       git -C "<root>/.worktrees/<unit>" diff <branch>...HEAD | git patch-id --verbatim
       moai -C "<root>" note <unit> 'Verified: <verdict> <head sha> patch-id <patch id>'

   `--verbatim` keeps whitespace, so a whitespace-only fix changes the id (git older than
   2.39 lacks it: use `--stable` and say so in the note). On `FAIL`, fix it yourself in a
   separate `fix:` commit — the verifier writes no code — and have the new head verified
   by a new subagent.
   A problem the base already has does not block: note it in one line and go on.
   Close the review issue with your decision, as hook rule 3 says.
6. Restack when the parent moves. If `Stacked on:` names a parent whose head changed
   after you branched, move your commits onto it:

       git -C "<root>/.worktrees/<unit>" rebase --onto worktree-<parent> <old parent head>

   Then carry the verdict as below.

   **Carrying a verdict** — Shipping step 3 and Autopilot-full step 4. A verdict covers a
   patch, not a commit. Each time the head moves after a `Verified:` note — a fix, a
   restack, the base merged in — take the patch id again and hold it against the note's.
   Only `PASS` and `PASS+NOTES` carry; a `FAIL` gets a new verifier for its fix (5).
   - The same id keeps the verdict. Write nothing.
   - A different id whose patch differs from the verified one in wording only — comments and docs;
     text the program prints is behavior, not wording — keeps the verdict without a verifier. Hold the two patches, not the two
     heads, since a restack or a base merge brings other work in between:
     `git -C "<root>/.worktrees/<unit>" diff <branch>...<verified head sha>` against
     `git -C "<root>/.worktrees/<unit>" diff <branch>...HEAD`. `<verified head sha>` is the
     head a verifier ran, never one a verdict was carried to. Write it again for the new head
     and name every file whose hunks differ, so a reader can check the call:

         moai -C "<root>" note <unit> 'Verified: <verdict> <new head sha> patch-id <new patch id> carried from <verified head sha> — wording only: <files>'

   - Anything else — code or tests changed, a conflict resolved, a minor fix — needs one
     new verifier at the new head (5) before the unit lands.
7. Land bottom-up — Shipping steps 2–4. A stacked unit lands only after its parent has
   landed on the base branch; then restack it onto the base branch (6, with the base
   branch in place of the parent) and land it. The forge decides how:

       moai -C "<root>" split --json        "forge" is "local" or "github"

   A missing value means `local`. Never guess it from `gh repo view`: the repository's
   setting is the answer. This flow sits between Autopilot-full (owners merge) and
   Autopilot-stack (do not merge), as the adapter's Divergences says.
   - **`github`** — the steps stand as upstream wrote them, with `gh`. Run Opening a PR
     (`moai pstack show opening-a-pr`): push the branch and open a pull request against
     its base with `gh pr create`, ready for review, never a draft, titled
     `type(scope): subject`. A stacked unit's pull request targets `worktree-<parent>`
     until the parent lands, then the base branch. Move the unit to `review`
     (`moai -C "<root>" mv <unit> review --from in_progress`). Then run Babysit
     (`moai pstack show babysit`) on your PR: conflicts first, then threads, then CI, and
     never rebase to resolve. A fix you push changes the patch id, so take it again (6).
     Landing is the person's, and a review-gated unit waits for their review. A message
     with `Reviewed by:` is their go: land as Shipping steps 2–4 say, `gh pr merge` with a
     `Refs: <id>` trailer when it squashes, and read it back with
     `gh pr view <pr> --json state,mergedAt,baseRefName` — a landed PR reads merged with
     the base branch as its base.
   - **`local`** — the member's branch is the PR; skip CI, `gh` and Bugbot with
     `Skipped in moai: <step>. forge is local.` Check first, before any merge. A stacked
     unit checks that its parent landed: `moai -C "<root>" show <parent> --json` says
     `done`. Until then its branch carries the parent's commits, and merging it would land
     them unverified — move the unit to `review`, note `Next: land after <parent>`, report
     `waiting: <parent>` and stop. A review-gated unit lands only after the person
     reviewed it, and the message says so with a `Reviewed by:` line. Without it, move the
     unit to `review`, note `Next: land after the person reviews worktree-<unit>`,
     report `waiting: review` and stop. Then, once it may land: write the title and body once as
     one note, `PR: type(scope): subject` and under it the `##` headings of Opening a PR,
     40 lines at most. Merge the base branch into the unit's worktree
     (`git -C "<root>/.worktrees/<unit>" merge <base branch> -m "<subject>"`), resolve a conflict there,
     run the repository's own test command there, and carry the verdict (6): a clean merge
     often keeps the id, though not when the base changed the lines beside yours, and a
     conflict resolution needs one new verifier (5).
     A stacked unit whose parent landed is restacked by 6 instead, and the merge is then a
     no-op. Last, merge it from the root into the base branch with `--no-ff`, as
     `references/worker.md` step 8 does, with the subject `type(scope): subject (<unit>)`
     unless the repository states its own, then remove the worktree and branch as its
     step 9 does. Both merges take a subject you give: git's own names the branch, and
     with it `<unit>`. The base merge's is the repository's form, else
     `merge: take in <base branch> (<unit>)`.
8. Close only what landed on the base branch — `moai -C "<root>" mv <unit> done` — never
   a unit whose pull request is still open. Then write the model line (9-1 — a subagent
   worker skips it and names its model in the report) and `Next:` (11), and report (12): the unit, its `Verified:` line, and the merge hash or the pull
   request.
