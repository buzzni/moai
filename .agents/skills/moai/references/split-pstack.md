# Splitting by the pstack rule

Read this when `moai split --json` says `"rule": "pstack"`. It replaces fork 3's "one epic
plus three to seven issues" in `references/commands.md`; asking the person once, the
running milestone and the deadline stand as fork 3 says. The rule follows Lauren Tan's
pstack: **one pull request is one change with its own evidence.**

**The procedure is upstream's.** Follow the Multi-phase plan playbook step by step.
`moai pstack show multi-phase-plan` prints it; it is
`<pstack>/skills/poteto-mode/playbooks/multi-phase-plan.md`, where `<pstack>` is what
`moai pstack path` prints. moai's word map is `moai pstack show docs/harness/moai.md`;
its Tracker section is the part planning uses. This file only carries the playbook's
words over to moai and adds this repository's rules. Where it and the playbook disagree,
the playbook wins. Three things stand over it: the brief that sent you here (what you
may ask, the form of your reply, whether the epic is made), this repository's own rules
as fork 3 gives them (the yes before an epic exists, the milestone and the deadline) and
the delegation under `Person: away`. The word map says the same. Each section below
names the playbook step it carries over.

| The playbook says | In moai |
|---|---|
| plan file | the epic, its body, and one member per pull request, made with `moai add --from` |
| PR, PR id | a member issue: its member id once the epic exists, its number in the plan before |
| the checkboxes of a PR's section | the sections of the member's body |
| plan path | the epic id (a draft plan file until the person says yes) |
| trunk | the base branch the supervisor sets (`Base branch:`) |
| the operator | the person |

You own the plan, not the code. The plan is the deliverable: do not implement, and do
not pick up any member.

## Whether to plan (Multi-phase plan steps 1 and 2)

- **Skip the plan** when the change is one or two files with an obvious approach: say so,
  recommend the one issue it is (`moai add`, fork 1), and stop. No epic.
- Settle an open question with a quick prototype before you write, as
  `moai pstack show prototype` says. What no run can settle goes to the person, as the
  playbook says — through the brief that sent you, which may have you return it as a
  `gap:` line instead of asking.

## The unit (Multi-phase plan step 3)

- **One member is one pull request** — one change a reviewer can check on its own, with
  its own evidence. A member that needs two unrelated proofs is two members.
- **The epic is the program** — why these changes land together and in what order.
  There is no count to hit: as many members as there are separately verifiable changes.
  The principle behind it is `moai pstack show principle-sequence-verifiable-units`.

## Order and the dependency graph (Multi-phase plan step 3)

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

## The epic body (Multi-phase plan step 3)

Besides the usual sections, open with what changes, then the members in landing order
and the graph in one list — which are independent, which stack on which, and the files
each may touch. Name the **review-gated** members (below) and what stays unproven after
the last one lands.

## Each member's body (Multi-phase plan steps 3 and 4)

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

## Handing back (Multi-phase plan step 5 and Reply)

Hand back the plan and stop; execution starts on the person's explicit go. In moai that
go is the yes before the plan becomes an epic, as fork 3 says, and nothing is picked up.
With `Person: away` the supervisor's delegated approval stands for it, and it is left as
a `Decided alone:` note on the epic.

The brief that sent you here outranks this file and the playbook on three things:
whether you may ask, the form of your reply, and whether the epic is made at once.

- **A drafting brief** (`/moai-plan`) makes nothing and returns its fixed lines. Put the
  plan's review-gated set and what stays unproven in the epic body file, where the
  person reads them. A plan skipped under step 1 is `gap: skip the plan — one issue:
  <title>`, with no files.
- **An unfolding brief** (the supervisor's) makes the epic as that brief says, and any
  approval it needs is the supervisor's, not yours. A plan skipped under step 1 is
  `not unfolded: <reason>`, with the one issue recommended in the reason.
- **No such brief:** the Reply is the epic id (a draft plan file before the epic
  exists), the members with their `after:` lines, the review-gated set, and what stays
  unproven.
