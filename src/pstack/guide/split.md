# Splitting by the pstack rule

Read this when `moai split --json` says `"rule": "pstack"`. It replaces fork 3's "one epic
plus three to seven issues" in `references/commands.md`; asking the person once, the
running milestone and the deadline stand as fork 3 says. The rule follows Lauren Tan's
pstack: **one pull request is one change with its own evidence.**

## The unit

- **One member is one pull request** — one change a reviewer can check on its own, with
  its own evidence. A member that needs two unrelated proofs is two members.
- **The epic is the program** — why these changes land together and in what order.
  There is no count to hit: as many members as there are separately verifiable changes.
- **Skip the plan** when the change is one or two files with an obvious approach: say
  so and make one issue.
- Settle an open question with a quick prototype before planning. Ask the person only
  what no run can settle — a product or preference call.

## Order and the dependency graph

- Write the members in **landing order** — the order they merge.
- Under a member that builds on another, put an `after:` line: the number of the issue
  it waits on in the same epic (1 is the first) or an existing id. It becomes
  `blocked_by`.
- **A member with no `after:` is independent.** It branches from the base branch and
  lands on its own, side by side with the others.
- **A member with one `after:` stacks** on that issue's branch. It can start once that
  issue is picked up — `moai ready --json` lists it under `stackable` with the parent in
  `on` — and it lands after the parent.
- **A member with two or more `after:` targets does not stack**, even once all but one
  have landed: the remaining parent's branch may predate the others. It waits until
  every target has landed, then branches from the base branch like an independent one.
- Draw an edge only where the code builds on the other change, not to impose an order
  you merely prefer. Each edge serialises work.
- Two members that would edit the same file without building on each other become one
  member or get an `after:` — otherwise they collide at merge.

```sh
moai add --from plan.md --body - <<'EPIC'
<the epic body below>
EPIC
```

with `plan.md`:

```
# Snapshot recovery
- [p1] write the snapshot atomically
- [p1] recover a truncated last line
  after: 1
- [p2] report recovered lines in status
  after: 2
- [p2] document the snapshot format
```

## The epic body

Besides the usual sections, open with the members in landing order and the graph in
one list — which are independent, which stack on which, and the files each may touch.
Name the **review-gated** members (below) and what stays unproven after the last one
lands.

## Each member's body

Pass the bodies separately (`moai edit <member> -b -`). Each has these sections:

- **Depends on** — the `after:` targets and what it builds on in them; `none` for an
  independent member.
- **Files** — the files it may touch. Members that run side by side share none.
- **The change** — the one change it builds.
- **What you will see** — the observable result once it lands.
- **Verification** — three boxes. A member is verified only when all three are ticked:
  - `- [ ] unit` — the tests that prove it.
  - `- [ ] live` — drive the real surface (the CLI, the screen, the API) through a
    concrete scenario with a pass predicate. Tests alone are not enough.
  - `- [ ] perf` — the metric, the probe, the baseline measured on the base branch first
    and the number that fails; `n/a: <why>` when nothing measurable moves.
- **Review-gated** — `yes` when the change alters an interaction a person uses; it then
  waits for the person's review before it lands. Otherwise `no`.
