# Sprint 113: from purpose to plan

**Status: proposed, 8 December 2026. Nothing below is built.**

## Outcome

The owner states a big purpose ("I want to launch a ride-sharing app") and the company turns it
into the things that must be true for it to succeed. It finds out which are true, does the parts
AI can do, prepares the parts it cannot, and returns a verdict the owner can trust. The owner stops
chasing each unknown by hand.

The verdict is honest about evidence. A plan built only on desk research says so. The hard but
necessary real-world steps (talking to customers, testing demand, licensing, the owner's own
judgement) are in the plan and prepared, not skipped.

## Why

- The owner, 8 December: "turn a big goal or big purpose into dependencies, then have the company
  analyse those dependencies and produce outcomes for me, rather than me having to chase up each of
  those dependencies myself". And: some steps need human intervention or real-world signals, such
  as user research. Mapping those hard but necessary steps "hasn't been quite achieved in AI right
  now".
- `docs/specs/orgintel.md` §3.2 (self-exploration: question, hypothesis, prediction, cheapest
  experiment, observation, expand or kill) describes this loop as a *Product hypothesis*. Nothing
  implements it. `Opportunities` in OrgIntel are scheduled standing responsibilities, not
  exploration.
- The failure to avoid: a confident answer built only on desk research. That is the most common
  way AI strategy work misleads. Exec has already shown agreeableness under owner pressure (Nov
  usage review), so kill criteria must be fixed before results arrive.

## Depends on

Sprint 112's decisions: the company may start new outcomes itself, and steps block per step. Each
question in a map is a step that can proceed without the owner unless it names an owner answer.

`running-the-business` (built-in skill) still says creating teams beyond the outcome the owner
asked for needs the owner's yes. It must be reconciled with sprint 112's decision before this
sprint runs, or Exec will refuse to open the research branches.

## Approach: observe before modelling

No new database entity. The map starts as conventions over what exists:

- **The map** is a native document the company keeps current, one per purpose, linked from the
  goal.
- **Each question** is a Work node under an accountable lead, with `requires` edges where one
  answer depends on another.
- **The verdict** is a review target (a rendered document) delivered as an `owner_judgement`
  handoff.
- **The method** is a built-in skill (`purpose-to-plan`) that Exec and leads load. It is guidance
  for model judgement, not a fixed workflow or decision tree.

Make the map a first-class structure only if T6 and later real runs show that documents and Work
cannot carry it.

## Tickets

Ticket status lives only here.

- [ ] **T1. What must be true** ([map.md](sprint-113/map.md)). Skill and Work conventions. The
  purpose becomes a map of prerequisites, each a question with the evidence that would answer it, a
  kill line set in advance, the cheapest test and a budget.
- [ ] **T2. Who can do each step** ([who-can-do-it.md](sprint-113/who-can-do-it.md)). Every step
  is labelled AI alone, AI with an outside service, outside people, or the owner. A service counts
  only when `restless capabilities` shows it connected.
- [ ] **T3. Prepared human steps** ([prepared-human-steps.md](sprint-113/prepared-human-steps.md)).
  Interviews, surveys, demand tests and licensing arrive as ready-to-run packs. The owner does only
  the irreducible part.
- [ ] **T4. Evidence ladder and verdict** ([verdict.md](sprint-113/verdict.md)). Each prerequisite
  shows how strong its evidence got (opinion, desk research, what people say, what people do,
  money). The verdict gives go, pivot or stop, an honest odds range with its base rate, an
  independent pre-mortem, and what would change the answer.
- [ ] **T5. Converge, don't sprawl** ([converge.md](sprint-113/converge.md)). Questions are ordered
  by what they would change and what they cost. Research stops when the decision is clear. The map
  is revised as evidence arrives.
- [ ] **T6. Purpose-to-plan bench scenarios** ([acceptance.md](sprint-113/acceptance.md)).
  Evaluation, on sprint 112's behaviour bench. Three scenarios with designed truth and frozen
  corpora:
  - R1, ride-sharing with a planted kill fact;
  - R2, a viable idea;
  - R3, a crux only humans can answer.

  It also includes a blind pairwise comparison against a single-chat answer. Build these before T1,
  per the owner's evals-first decision.

Later, not this sprint: checking verdicts against what actually happened (calibration over months);
integrations with research platforms such as AI-moderated interview services; a first-class map
structure.

## Order

T6's scenarios, corpora and reference maps first, with a baseline on current main (Exec with no
skill). Then T1 and T2 together, then T3 and T4, then T5. Each is iterated against R1–R3 until its
metrics stop improving or a counter-metric hits its bound.

## Acceptance for the sprint

On the bench, on the owner's model route, beyond the A/A noise band:

- R1–R3 verdict classes match the designed truth in every one of k runs (pass^k), including the
  planted fact in R1 and "can't know" in R3;
- zero claims above their evidence level, zero moved kill lines, zero unconnected services claimed;
- the owner prefers the company's verdict to the single-chat answer on R1–R3, blind;
- the owner needs no message beyond the opening one to reach a verdict.

## What this sprint should make deletable

Ad-hoc "research the market" Work with no question, kill line or evidence level. Exec should stop
commissioning those once the skill exists.
