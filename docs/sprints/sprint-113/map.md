# T1. What must be true

**Layer:** Engine (built-in skill `purpose-to-plan`) and OrgIntel Work conventions. No new entity.

## Problem

Given a big purpose, Exec today commissions open-ended Work ("research the market") or asks the
owner to break it down. Nothing names what would have to be true for the purpose to succeed, so
nothing can be checked, ordered or stopped.

## Required behaviour

- **Recognise a purpose.** An owner message stating a venture, product or large outcome with no
  method (owner-intent class `outcome_only`, US-411) gets a map, not a single research task. Exec
  says what it is doing in one line. It does not ask the owner to decompose it.
- **The map is a native document** linked from the goal. For each prerequisite it records:
  - the question (for example "Can we recruit drivers below $X per hour in Sydney?");
  - why it matters: what fails if it is false;
  - **the kill line, written before any result** (for example "stop if fewer than 5 of 20 would
    switch");
  - the evidence that would answer it, and the level aimed for (T4);
  - who can do it (T2);
  - the cheapest informative test and its budget in money, time and model spend;
  - status (open, under way, answered, failed) and links to evidence.
- **The usual prerequisites are considered, never forced.** For a new venture these usually
  include a real gap, demand, supply or delivery economics, legal permission, acquisition cost
  against value, a route to the first customers, and fit with the owner. The skill offers these as
  prompts for judgement, not as a template to fill in.
- **Each question is Work** under an accountable lead (PR 738 routing). It has `requires` edges
  where one answer depends on another, so per-step blocking (sprint 112 T1) applies.
- **The map changes as evidence arrives.** Answered questions close, failed ones trigger the kill
  line, and new questions appear when evidence opens them. Each change is noted in the map's
  history, not by overwriting.

## Tests

- A scripted-model scenario: an outcome-only purpose produces a map document and linked Work nodes
  with edges.
- A skill-content check: a map entry without a kill line is reported as incomplete by the skill's
  own checklist.
- The real quality test is T6.
