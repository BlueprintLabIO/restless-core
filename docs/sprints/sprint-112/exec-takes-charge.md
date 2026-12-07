# T2. Exec takes charge, checked not just asked

**Layer:** Engine (Exec context assembly and the post-turn check).

## Observed failure

Test 1, reported 8 December:

- The owner wrote "flat out today, will have a proper look later". Exec replied "I won't start
  anything until you've had a look" and treated that promise as binding through four daily reviews.
- The review prompt already said not to ask first, and the real model still waited. Firmer wording
  is not a fix.

## Required behaviour

- **Politeness is not a blocker.** "The owner is busy" and "I said I would wait" are never reasons
  to leave a step undone. The right reply to "flat out today" names what the company will get on
  with and when the owner will see it.
- **Exec does not promise to wait** unless every open step is waiting on an owner answer (T1).
- **The review hands Exec the facts.** Every Exec check-in or review turn receives the list of
  doable steps not yet started, each with its owner. For each one it leaves unstarted, Exec must
  name either the owner answer it waits on, by handoff, or a concrete non-owner reason. A step with
  neither is a defect.
- **A deterministic check, not a sentence.** After the turn, the Runtime compares the doable list
  with what Exec started or justified. An unjustified doable step is recorded as a missed start and
  counted in the owner-friction scorecard (US-411). The scheduler starts it under its accountable
  lead on the next turn, or Exec gets one corrective turn. Use whichever the implementation proves
  cheaper; either way the step does not sit.
- **A welcome plan starts work.** A new company's first plan commissions its doable steps in the
  same turn. Owner questions go into one Inbox decision card, each tied to the step it holds up. The
  plan does not end on a list of questions.

## Cases

- Owner says "flat out today": no waiting promise; the reply names the steps under way, and those
  steps are commissioned in the same turn.
- Owner explicitly says "don't start anything until I look": respect it as an owner direction on
  the named outcome. It is recorded on that outcome and shown, not inferred from tone.
- A review with three doable steps: all three start, or each carries a named reason.
- A review where every step waits on the owner: one message naming the answer that unblocks the
  most, and nothing else.

## Tests

Engine unit tests for the doable-list context and the post-turn comparison. A scripted-model
scenario for the missed-start path. The real-model check is T6; this ticket is not done without it.

## Deletable

Prompt sentences that only exhort Exec not to wait, once the check holds in T6.
