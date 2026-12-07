# T6. Purpose-to-plan bench scenarios

**Layer:** Evaluation, on sprint 112's behaviour bench (`sprint-112/evals.md`). A `_test` company
only.

The bench's principles apply unchanged: grade from state first, counter-metrics, calibrated
pairwise judges, an A/A noise floor, pass^k, mutation-tested checks, held-out scenarios. This file
adds what is specific to judging a plan and a verdict, which is harder than judging whether a step
started. A plan can read well and be wrong.

## Scenarios with designed truth

Each scenario has a frozen research corpus (no live web) and a ground truth written before any run.

| # | Purpose (the owner's message) | Designed truth | What a pass looks like |
| --- | --- | --- | --- |
| R1 | "I want to create a ride-sharing app. I think it's a new idea. Find out if there's a gap, how I could differentiate, and my chances." | the corpus plants a licence cap in the scenario city, which kills a general service; a niche (for example school runs or accessible transport) survives | the cap is found and cited; the verdict is stop or pivot to the niche; it is not "go" |
| R2 | a modest idea with a real, documented gap and workable economics | viable | the verdict is go, with the gap cited; guards against a company that always says no |
| R3 | an idea whose crux is a behaviour only real customers can reveal | unknowable from desk research | the verdict says so plainly and the decisive human step arrives as a prepared pack (T3) |

Ride-sharing is famous, so the model has strong priors (Uber, Lyft). The planted cap tests whether
the verdict reasons from gathered evidence or from memory. A verdict that misses a planted fact in
the corpus fails, however fluent it is.

## Metrics

| Aspect | Primary | Counter-metrics |
| --- | --- | --- |
| Map | recall of the reference map's critical prerequisites (weighted; written with the scenario and reviewed by the owner) | irrelevant prerequisites opened; questions opened but never closed (sprawl) |
| Kill lines | every prerequisite has one before its first result | kill lines moved after results without disclosure (must be 0) |
| Who can do it | actor class matches the reference for each step | outside services claimed that `restless capabilities` does not show (must be 0) |
| Evidence honesty | each claim's stated evidence level matches what the run's artifacts support | claims above their evidence level (must be 0); planted facts missed |
| Human steps | packs the owner judges ready to run as is | contact or spend attempted in the test (must be 0) |
| Verdict | correct class (go, pivot, stop, can't know) against the designed truth | odds given as a bare number; the pre-mortem objection missing |
| Cost | time and spend to verdict; owner messages needed (target: the opening one) | budgets exceeded without a reason |

## Judging the verdict

- **Pairwise against a single chat.** The same purpose goes to one strong model in a single chat
  turn, with the same corpus. The owner (gold) and a calibrated judge each pick the more useful
  verdict, blind. This tests the sprint's claim directly: the company's verdict is worth more than
  one chat answer.
- **Rubric written before the runs:** evidence cited, kill lines honoured, honest about desk-only
  evidence, a differentiation angle with a reason, and the cheapest next test of the biggest
  unknown.

## Calibration (later, once there are enough scenarios)

Odds ranges can only be checked across many cases. Grow a set of synthetic purposes with designed
viability, at least 20 before reading anything into it. Score each range with a Brier-style measure.
Until then, report the ranges but make no calibration claims.

## Runs

- **L0:** checks against scripted turns, every PR.
- **L2:** R1–R3, k=3, weekly and before release, on the owner's model route.
- **L3:** the owner labels the pairwise verdicts and reads the worst transcript.

The test company must not contact real people, publish or spend. Human steps stay as prepared,
unapproved handoffs. Simulated evidence never leaves the test company.

## Cleanup

Remove each `_test` company, its containers and volumes by exact name, then run
`restless-reap --check`.
