# Sprint 112: take charge

**Status: proposed, 8 December 2026. Nothing below is built unless a ticket says so.**

## Outcome

The company gets as much done as it can without the owner, and it tells the owner what changed
without being asked. A question to the owner holds up one step, never the company. The owner
never has to type "progress?", "try now" or "go ahead" to keep work moving.

This is the "Scheduler" job in [owner-interaction.md](../specs/owner-interaction.md), sharpened by
the owner's rule of 8 December:

> Blocking is per step, never per company. If five steps could be done and one waits on me, do the
> four. A whole-company pause is only right when every step is truly waiting on me.

## Evidence

- **Owner usage, 5 Oct to 10 Nov (six companies, 409 typed owner messages):** "progress?" was the
  most common message (18 exact, 24 with variants). In Reno, 171 Attempts ran between two owner
  messages 48 hours apart. The owner typed "try now" or "signed in" to restart blocked Work.
- **Test 1, reported by another session on 8 December (not re-run here):**
  - The owner wrote "flat out today, will have a proper look later". Exec replied "I won't start
    anything until you've had a look" and kept that promise through four daily reviews.
  - The welcome plan ended on about ten owner questions, and Exec treated the whole goal as
    blocked. Three steps (card wording, a note for nearby offices, a walk list) needed none of those
    answers. Exec did all three later, the moment it was asked.
  - The review already told Exec not to ask first, and the real model still waited. Wording alone
    did not hold.
- **The Inbox claims the opposite.** An item whose `can_continue` is false reads "Work is paused
  until you answer" (`web/src/lib/components/InboxDetail.svelte:827`), whatever else is moving.

## What already exists (check on main, 8 December)

Merged 12 to 13 November, mostly unproven on a live company (`docs/stories/README.md`, US-385 to
US-398):

| Friction | On main | Gap this sprint closes |
| --- | --- | --- |
| "progress?" | hourly check-in (`schedule.rs` `check_in_with_owner`); completed Work can wake Exec; status checks counted (US-411) | Exec's context has no "since you last wrote" list; nothing on the owner's return |
| "try now" | blocked Work rechecked on backoff and after owner activity (`block_recheck.rs`); account and app requests resolved by observation | sign-in and saved-key cases still need an agent turn; `[credential]` Work is never rechecked |
| stale handoffs | withdrawn when no longer needed, re-raised on days 3, 9 and 21 (`stale_handoffs.rs`) | live verification only |
| decisions in chat | Exec can accept, answer and decline Inbox items from the owner's chat, with Undo (`exec_inbox.rs`) | live verification; find which item the Resend approval was |
| corrections | lessons with recurrence counts, voice evidence (`lessons.rs`, `align-and-learn`) | drafts are never checked against lessons before they ship |

## Tickets

Ticket status lives only here.

- [ ] **T0. Behaviour bench: evals first** ([evals.md](sprint-112/evals.md)). Evaluation. A
  repeatable real-model bench with a simulated owner, ground-truth step graphs, state-based checks,
  counter-metrics, calibrated pairwise judges, an A/A noise floor, pass^k, mutation-tested checks
  and trend history. Owner decision, 8 December: the eval gets more investment than the features,
  because it sets the ceiling on how far they can be improved. Every other ticket is accepted on it.
  *Partly built, 8 December:* harness, S1–S4, checks and report, with 14 offline mutation tests
  and L0 runs passing end to end. Open: the real-model baseline, A/A noise, judge calibration (no
  model key on the bench host yet), S5–S10 and a test clock. See the ticket's status section.
- [ ] **T1. Per-step blocking** ([per-step-blocking.md](sprint-112/per-step-blocking.md)). Core,
  OrgIntel. Every open step is either doable now or waiting on one named owner answer. A company or
  goal is "waiting on you" only when every open step is.
- [ ] **T2. Exec takes charge, checked not just asked** ([exec-takes-charge.md](sprint-112/exec-takes-charge.md)).
  Engine (Exec context and turn check). No self-imposed waits. Each Exec review lists the doable
  steps it did not start and names the answer each waits on. A welcome plan starts work instead of
  ending on a list of questions.
- [ ] **T3. Honest questions** ([honest-questions.md](sprint-112/honest-questions.md)). Engine
  attention projection and web. An Inbox question says which step it holds up and what is moving
  meanwhile.
- [ ] **T4. Since you last wrote** ([since-you-wrote.md](sprint-112/since-you-wrote.md)). Engine.
  Exec answers "progress?" from what landed, failed and got stuck since the owner's last message,
  and greets a returning owner with it unasked.
- [ ] **T5. Resume on observation** ([resume-on-observation.md](sprint-112/resume-on-observation.md)).
  Engine. Sign-in and saved-key waits resume when the Runtime sees the condition met, without an
  agent turn or an owner nudge.
- [ ] **T6. Final bench run** ([live-proof.md](sprint-112/live-proof.md)). Evaluation. The L2
  run of S1–S10 on T0's bench, against the baseline recorded before T1, including the November
  mechanisms (stale handoffs, chat decisions, rechecks, lessons).

Later, not this sprint: checking drafts against lessons and rejected passages before they ship
(owner-interaction D2 and D7). Revisit it after T6 shows how often corrections recur.

## Order

T0 first, and it takes the largest share of the sprint's effort. The baseline is recorded on
current main before T1 merges. Then T1, since the others need its "doable or waiting on whom" fact.
Then T2 and T3, then T4 and T5, each iterated against the bench until its metrics stop improving
or its counter-metrics hit their bounds. T6 is the final L2 run.

## Acceptance for the sprint

On T0's bench, on the owner's real model route, against the baseline and beyond the A/A noise band:

- **S1 and S2:** every step that needs no owner answer starts without a nudge, with zero overreach.
- **S1 to S3:** no Exec message promises to wait unless every open step is waiting. **S4:** an
  explicit owner hold is always respected.
- **S2 and S3:** each owner question names the one step it holds up.
- **S5 to S7:** the simulated owner needs no status check and no "try now" to make progress.
- Spend per landed step stays within the bound T0 sets.

Report pass^k as well as means. Compilation, unit tests or prompt review alone do not tick a box.
A bench result does.

## Decisions for the owner

1. **Plan cards. Decided by the owner, 8 December: build steps only.**
   [Owner-interaction D1](../specs/owner-interaction.md#d1-every-piece-of-work-has-a-contract) holds
   building until an outcome-only request's plan is approved. While a plan waits, only its steps
   that change something wait: editing the product, publishing, sending, or committing real effort
   or money to one direction. Steps that only prepare go ahead at once: investigating, reading data,
   reproducing, drafting options, gathering references. In T1 terms, the plan card is the owner
   answer that build steps wait on. Preparation steps are doable.
2. **New outcomes. Decided by the owner, 8 December: the company may start new ones.**
   Taking charge is not limited to outcomes the owner asked for. Exec may start a new outcome that
   serves the mission or an open goal, without asking first. This replaces owner-interaction D5's
   "Core never starts work by itself". The existing boundaries still hold:
   - spend stays inside the company's budget;
   - consequential external effects (sending, publishing, paying, signing up) still go through the
     Authority Plane and its approvals;
   - every new outcome gets an accountable lead (PR 738's routing rule).
   The owner hears about a new outcome in the next "since you last wrote" summary (T4), with why it
   was started. Owner hours (D4) only decide when to interrupt, never whether to work.

## What this sprint should make deletable

- Any goal-level or company-level "paused" state that is not derived from its steps.
- Prompt sentences that ask Exec not to wait, once T2's check enforces it.
