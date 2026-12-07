# T1. Per-step blocking

**Layer:** OrgIntel (Work and handoff state), with a derived projection the engine reads.

## Observed failure

In test 1 (reported 8 December), Exec's plan held about ten owner questions, and Exec treated the
whole goal as blocked. Three steps needed none of those answers and were done at once when asked.
Nothing in the company states which step a question holds up, so "the goal waits on the owner" is
a model's impression rather than a fact anyone can check.

## Required behaviour

- **A step exists as Work.** A plan step the company intends to do becomes a Work node when it is
  doable, not a line in `current-plan.md`. Exec's plan may keep sequencing and reasoning. A doable
  step that is not Work is invisible to scheduling, the board and the checks in T2 and T3.
- **Every open step is in exactly one state:**
  - *doable:* proposed or active, with every `requires` edge satisfied;
  - *waiting on an owner answer:* blocked, linked to one open handoff whose requested action names
    the answer needed;
  - *waiting on something else:* blocked on a named non-owner fact (an outside reply, a quota, a
    dependency), with its resume condition.
- **Blocked on the owner means linked to a handoff.** Work cannot become blocked on the owner
  without an open handoff for it. Resolving or withdrawing that handoff makes the Work doable again
  without an agent turn.
- **"Waiting on you" is derived per goal and per company.** It is true only when that goal or
  company has open steps and every one of them is waiting on an owner answer. No separate paused
  flag exists for a goal or a company. The derived state carries the one answer that would unblock
  the most steps.

## Cases

- Five open steps, one waiting on an owner answer: four are doable and the goal is not waiting on
  the owner.
- Every step waiting, on three different answers: the goal is waiting, and the projection names
  the answer that unblocks the most steps.
- Two steps waiting on the same answer: answering once makes both doable.
- A step `requires` a waiting step: it is waiting through the dependency and names the same answer.
- A withdrawn handoff (stale-handoff cleanup) makes its Work doable or retired, never orphaned in
  blocked.

## Tests

OrgIntel behavioural scenarios on a disposable Postgres for each case above. One engine test checks
that the projection is computed without a model call.

## Deletable

Any goal-level or company-level waiting or paused state not derived from its steps. Audit
`attention.rs` `can_continue` sources and the check-in's "waiting on you" count against this rule.
