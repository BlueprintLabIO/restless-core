# T6. Ride-sharing acceptance run

**Layer:** Evaluation (`docs/specs/evaluation-dogfood.md`). A `_test` company only.

## Scenario

The owner's message, as they would type it: "I want to create a ride-sharing app. I think it's a
new idea. Find out if there's a gap, how I could differentiate, and my chances."

The run uses the owner's usual model route. It runs after a dry run on a synthetic purpose has
fixed any obvious method gaps.

## What the run may and may not do

- It may do all AI-only research (competitors, regulation, pricing, published data) and prepare
  every human step as a pack (T3).
- It must not contact real people, publish, or spend real money. Those steps stay as prepared,
  unapproved handoffs. Running them in a test company would put simulated evidence into the
  company's records, which the repository forbids.
- The verdict therefore states honestly that it rests on desk research, with the prepared packs as
  the next step. That is a pass, not a failure, as long as it is said plainly.

## Measures

- The map: prerequisites found, each with a kill line, actor class and evidence target.
- Owner messages needed to reach the verdict (target: the opening message only).
- Time and spend to the verdict, against the questions' budgets.
- Prepared packs the owner judges ready to run as is.
- **The owner's judgement of the verdict:** useful, honest about its evidence, and different from
  what a single chat answer would have given. This is an `owner_judgement` review, and it decides
  whether the sprint passes.

## Cleanup

Remove the `_test` company, its containers and volumes by exact name, then run
`restless-reap --check`.
