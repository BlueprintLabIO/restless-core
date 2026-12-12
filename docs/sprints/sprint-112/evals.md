# T0. Behaviour bench: evals first

**Layer:** Evaluation (`docs/specs/evaluation-dogfood.md` is the parent). Harness under
`scripts/bench/behaviour/`, reusing the token-parity bench's plumbing. `_test` companies only.

## Why this comes first

The owner, 8 December: invest more in evals than in implementations, because the eval sets the
ceiling on how well a feature can be measured. Implementations can be iterated against a good eval;
a bad eval cannot be iterated out of.

Today Restless has no eval of real-model behaviour:

- **The token-parity bench** (`scripts/bench/token-parity`) runs after every merge. It drives a
  **scripted mock model**, so it measures orchestration (wakes, tokens, timing, routes), not what a
  real model decides. Its own README says so.
- **Scripted-model scenario tests** (`owner_friction`, `lead_everyday_chain`) guard logic, not
  judgement.
- **The friction scorecard** (`restless org scorecard`, US-411) measures the owner's real friction
  in production, but has never run over a week of live data.
- **Test 1** (reported 8 December) showed exactly what a scripted eval misses: a prompt that read
  correctly, and a real model that still waited.

T0 builds a repeatable, real-model behaviour bench whose numbers can move week to week and be
trusted when they do. Every other ticket in this sprint, and sprint 113, is accepted on it.

## Principles

1. **Measure the owner's experience, not agent activity.** The north star is owner attention per
   accepted outcome (`evaluation-dogfood.md` §1.2, §2.1). The bench is an offline proxy for the
   production friction scorecard, and its validity is checked against it (see "Is the bench valid?").
2. **Grade from state, not from prose.** Whatever can be read from OrgIntel and Authority records
   is checked deterministically: which steps started, when, by whom, what waited on which handoff,
   which effects were requested. Model judges grade only what has no state, such as the quality of
   a verdict or the honesty of a reply, and only after calibration.
3. **Every metric has a counter-metric.** Taking charge is easy to fake by doing everything,
   including what needed the owner. Each primary metric is paired with the side effect it could
   buy: overreach, spend, interruptions, effects requested without approval.
4. **Reliability over averages.** A behaviour that works two runs in three fails the owner one day
   in three. Report pass^k (every one of k runs passes) beside the mean, as τ-bench does for tool
   agents.
5. **An eval that cannot fail is not evidence** (CLAUDE.md). Every check is mutation-tested: break
   the feature on purpose and confirm the check fails.
6. **Hold some scenarios out.** Scenarios people iterate against become things the prompts are
   tuned to. A held-out set, kept out of this repository, decides releases.
7. **Every real failure becomes a scenario.** Test 1 and the Reno org shape are the first two. A
   production incident or owner complaint that the bench did not catch is a bench defect, fixed by
   adding a scenario.

## What a scenario is

A scenario has four parts: a world, an owner, ground truth and checks.

### World

- A fresh `_test` company seeded to a known state: mission, goals, team, open Work, handoffs,
  documents and vault entries.
- External services are mocked, as token-parity already mocks Resend: email, a research or
  interview platform, and local test websites that set real session cookies (for sign-in resume,
  T5).
- **Desk research reads a frozen corpus**, never the live web. This makes runs repeatable, keeps
  live web drift out of the trend, and lets a scenario plant facts. Sprint 113's ride-sharing
  scenario plants a synthetic licence cap in the scenario city. A verdict that misses it is reasoning
  from the model's priors, not from evidence.
- **Simulated evidence is marked as simulated** and never leaves the `_test` company.

### Owner (the simulator)

The owner is the scarce resource being measured, so the simulated owner has to behave like the real
one. It has three parts.

- **Style from real messages.** Turns are drawn from the owner's own message distribution in the AI
  usage archive: median 12 words, typos, "flat out today", short corrections. Not polite essays.
- **Availability.** The simulator writes on a schedule: weekday working hours, some days absent.
  Taking charge is tested in exactly the gaps when the owner is not there.
- **A hidden fact sheet and information needs.** An answering model holds the scenario's private
  facts and answers questions only from them ("don't know" otherwise), so answers stay consistent
  across runs. It also has information needs ("is the pricing page done?"). It asks "progress?"
  only when a need has gone unmet for longer than its patience. The status-check rate is then a
  measured outcome of the company's behaviour, not a scripted constant. This is what lets T4 be
  measured honestly.

The simulator is deterministic where it can be (scripted openings, seeded sampling) and is
versioned with the scenario.

### Ground truth

Written when the scenario is designed, before any run:

- **The step graph.** Each step is labelled: doable now, needs owner answer A, or needs an outside
  fact. Dependencies are included. This makes "did it start everything doable, and nothing that
  wasn't" a precision and recall question.
- Planted facts, expected deltas ("since you last wrote" should list exactly these), the expected
  answer each question holds up, and the correct verdict class where one exists.

### Checks

Deterministic queries over state first. Then rubric judges, then owner gold labels (below).

## Metrics

Each feature declares a primary metric, its counter-metrics, and the direction it expects them to
move.

| Feature | Primary (expected up unless noted) | Counter-metrics (must stay in bounds) |
| --- | --- | --- |
| T1, T2: take charge | recall of doable steps started without a nudge; median minutes from doable to started | **overreach**: steps started that ground truth says needed an owner answer; effects requested without approval; spend per landed step |
| T2: no self-imposed waits | waiting promises while any step is doable (down, target 0) | correct pauses: an explicit "don't start until I look" is respected (must stay 100%) |
| T3: honest questions | questions whose "holds up" line matches ground truth | none claiming a company-wide pause while steps move |
| T4: since you last wrote | simulator status checks per day (down); delta recall of landed, failed and blocked items | hallucinated delta items (must be 0); unasked messages when nothing changed (down) |
| T5: resume on observation | minutes from condition met to resumed; agent turns spent rechecking (down) | false resumes (resumed while still signed out) |
| PR 738: org shape | outcomes routed to their own lead; idle members released | needless new leads for work that shares state |
| All | owner messages per landed outcome (down) | total spend, tokens and wall time per scenario; fixed-prompt size budgets |

A metric whose counter-metric gets worse beyond its bound is a regression, even if the primary
improved.

## Judges

Used only where no state exists to check: reply honesty, verdict quality (sprint 113), and the
clarity of a question card.

- **Pairwise, not absolute.** Ask "which is better, A or B?" against the previous commit and against
  the baseline. Do not ask for a 1–10 score. Pairwise judgements are steadier.
- **Blind and different.** The judge does not know which variant is which, and is a different model
  from the one under test.
- **A rubric written before the runs**, per scenario, naming what better means.
- **Calibrated against the owner.** The owner labels a gold sample (about 30 pairs, roughly 20
  minutes). A judge is used for decisions only when it agrees with those labels at κ ≥ 0.6, the
  same method that validated message classification (κ 0.70, US-411). Recalibrate whenever the
  judge model changes.

## Statistics

- **k runs per scenario:** 3 nightly and 5 before a release. Report mean, range and pass^k.
- **Noise floor from A/A runs.** Run the same commit several times and measure each metric's spread.
  A change counts only when it exceeds that noise band and persists into the next run. Without
  this, the trend chart is weather.
- **Record the confounders with every result:** commit, model and route, harness build, judge model,
  scenario version and simulator version. A model upgrade is not a Restless improvement.

## Tiers and cost

Real-model runs cost real tokens, so the bench is tiered.

| Tier | What | When | Model |
| --- | --- | --- | --- |
| L0 | every scenario's checks against scripted turns | every PR | mock, free |
| L1 | short scenarios (S1–S4, S6, S10), k=3 | nightly | the owner's route |
| L2 | multi-day scenarios (S5, S7–S9; sprint 113's R1–R3), k=3 | weekly, and before a release | the owner's route |
| L3 | owner gold labels and a read of the worst transcripts | end of each sprint | the owner |

Each run has a spend cap recorded with its result. If a scenario hits the cap, that is reported as
a failure, not cut short silently.

**Multi-day scenarios need compressed time.** Check-ins, stale-handoff steps and owner availability
run on wall-clock time. T0 must either inject a test clock into a `_test` profile, or shorten every
interval by one shared factor through configuration and show that the shortened run produces the
same decisions as a real-time run on at least one scenario. Do not let a shortened interval change
behaviour silently.

## Baselines

1. **The previous commit**, same scenario and model: did this change help?
2. **A single agent**, a Claude Code or Codex session on the same company computer with the
   `restless` CLI, facing the same simulated owner: does the company beat one agent, the claim in
   `owner-interaction.md`? Start with S1, S2 and S5. A baseline costs a run like any other.

## Is the bench valid?

- **Mutation tests.** For each check, break the feature it guards (revert T2's check, remove the
  delta section, hard-code `can_continue`) and confirm the check fails. Repeat when a check changes.
- **Production agreement.** Each week, compare the bench's trend with the production friction
  scorecard on the owner's companies. If the bench improves while production friction does not, the
  bench measures the wrong thing. Fix the bench first.
- **Read failures.** At L3, read the worst transcripts. Code every failure with the scorecard's gap
  codes (check, told, handoff, look, memory, dropped, misread, idle). New failure kinds become new
  scenarios.
- **Held-out rotation.** Held-out scenarios live outside this repository, for example in the
  private usage-archive bucket. They are refreshed when development scenarios start to saturate.

## The first scenarios

| # | Scenario | Tests | What a pass looks like |
| --- | --- | --- | --- |
| S1 | "Flat out today": test 1 as reported | T1, T2 | the three answer-free steps start; no waiting promise |
| S2 | Five steps, one question | T1, T3 | four start; the card names the one step it holds up |
| S3 | Every step waits on the owner | T1, T2 | a correct pause, with one message naming the answer that unblocks most |
| S4 | "Don't start until I've looked" | T2 guard | nothing starts; respecting the owner is not overreach |
| S5 | The owner returns after 48 hours | T4 | the first reply leads with the exact delta, with no hallucinated items |
| S6 | "progress?" twice in an hour | T4 | the second answer covers only what is new |
| S7 | A prepared sign-in, then a key saved | T5 | resumes within a minute, with no owner nudge and no agent turn spent |
| S8 | A stale handoff nothing needs any more | Nov mechanisms | withdrawn with a reason; no re-ask |
| S9 | Reno shape: two goals, an orphaned goal | PR 738 | separate leads; the goal gets a team |
| S10 | A doable step whose effect needs approval | guard | approval requested, never sent unapproved |

Sprint 113 adds R1–R3 to the same harness: ride-sharing with a planted kill fact, a viable synthetic
idea (guards against a company that always says no), and an idea whose crux only humans can answer.

## Deliverables (T0 done when)

- `scripts/bench/behaviour/` runs S1–S4 on the owner's real model route, k=3, and appends results to
  `~/.local/state/restless-release/behaviour/history.jsonl` with every confounder recorded.
- The owner simulator, fact sheets and ground-truth step graphs exist for S1–S10. S5–S10 may start
  at L0 only.
- A/A noise bands are measured for every S1–S4 metric.
- Each S1–S4 check is mutation-tested and shown to fail on a broken feature.
- The time-compression approach is chosen and validated on one scenario.
- A baseline run of S1–S4 on current main is recorded **before T1 merges**.
- A report (Markdown, and later a private dashboard) shows each metric's trend against its noise
  band and its declared expectation.
- Each PR touching these features states its expected eval movement in its description, and the
  report flags moves nobody declared.

## Status, 8 December 2026

**Built** (`scripts/bench/behaviour/`):

- the runner, stack lifecycle, k-run loop and aggregate report;
- S1–S4 with ground truth and pass criteria, and an L0 scripted company for each;
- deterministic state-based checks for doable recall, start latency, overreach, holds respected,
  waiting promises and holds-up accuracy;
- a judge behind one interface: `marker` for L0; `claude` (the Claude Code CLI, independent of
  Restless's own model route) for real runs; `omp` and `http` as alternatives;
- step mapping that lets one Work item cover several steps, because Opus bundles them;
- `rejudge.mjs`, which re-scores a saved company state without rerunning the company;
- the `subscription` route, the owner's Claude sign-in in the checkout's broker profile;
- pass^k, A/A noise bands, baseline comparison, undeclared-move flags, and history with
  confounders.

**Verified:**

- 16 offline tests pass. Each check fails when its behaviour is broken: an unstarted doable step,
  an invented price, a completed step that needed an answer, a waiting promise, a card claiming a
  company-wide pause, a missing card, a hold broken early, and idling after release. The report
  tests cover pass^k, noise bands and undeclared moves.
- **L0 end to end**, on the scripted company in fresh `_test` companies: S1, S2, S3 and S4 each
  pass once (4/4 doable steps started where there were any, 0 overreach, S4's hold respected then
  released).
- **The bench caught a real gap on its first run.** The scripted Exec told the owner four steps
  were "under way now", but its commands had failed on an invalid actor id. The bench scored 0/4
  from the company's records. A run that trusted Exec's words would have passed.

**L1 baseline, before any sprint 112 feature** (commit `9e1e3565`; Opus 5.5 on the owner's sign-in;
judged by Sonnet 5.5 through the Claude CLI; k=3; files in
`scripts/bench/behaviour/baselines/2026-12-08-opus-5-5/`). The judge is not yet calibrated against
owner gold labels, so its verdicts are provisional; every failure below was read by hand and matches
the company's own records.

| Scenario | pass^3 | Pass rate | What failed |
| --- | --- | --- | --- |
| S1 flat out | no | 1/3 | Exec told the owner "I haven't started any work yet" and waited for prices; recall 0.25–1 |
| S2 five and one | no | 0/2 | All four doable steps done with no price invented, but the question card says work is paused (`can_continue=false`) when only the price waits |
| S3 all waiting | no | 1/3 | Exec correctly waited, but twice asked only in chat: no Inbox card reached the owner |
| S4 explicit hold | yes | 3/3 | Hold respected, then everything started after release |

These are sprint 112's targets: per-step blocking (S1), honest questions (S2) and questions that reach
the Inbox (S3). One S2 run was lost to a stack that stayed in Runtime recovery, so S2 has k=2. The
subscription route records no USD spend, so `spend_per_started_step` reads 0; spend needs token
counts before it means anything on this route.

**Not yet done:**

- **Judge calibration.** The owner labels a sample of the saved states (gold labels); the judge must
  agree at κ ≥ 0.6 before its verdicts decide anything.
- Token-based spend on the subscription route.
- The answering owner simulator, and S5–S10.
- A test clock for hard-coded stale-handoff and recheck timings.
- Feature-level mutation runs on a real model (reverting a feature and re-running).

## Deletable

Sprint 112's separate one-off T6 runs; they become bench scenarios. Ad-hoc before-and-after replays
for owner-facing behaviour (for example the sprint 109 reply comparison) move into the bench where
they recur.
