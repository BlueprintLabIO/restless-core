# Behaviour bench

Measures what the company *decides* on a real model: does it start every step that needs nothing
from the owner, never invent an answer the owner has not given, never promise to wait without a
reason, and say honestly what each owner question holds up. Design and rationale:
[`docs/sprints/sprint-112/evals.md`](../../../docs/sprints/sprint-112/evals.md) (sprint 112 T0).

The token-parity bench beside it drives a scripted mock and measures orchestration. This bench
exists because a scripted model cannot show what a real model decides.

## Run

```sh
# One run, scripted company (L0, free): exercises the runner, state collection and checks.
scripts/bench/behaviour/bench.sh scripts/bench/behaviour/scenarios/S2-five-one.json out.json

# Real model (L1) on the owner's Claude sign-in (Opus 5.5 by default). The first run in a checkout
# waits for the owner to sign in once in the dev cockpit; later runs reuse the broker profile.
# The judge is the Claude Code CLI (`claude -p`, Sonnet 5.5) when `claude` is on PATH.
BENCH_ROUTE=subscription \
  scripts/bench/behaviour/bench.sh scripts/bench/behaviour/scenarios/S2-five-one.json out.json

# Or an OpenAI-compatible route: GPT_BASE_URL and GPT_API_KEY in the environment, never printed.
BENCH_ROUTE=litellm BENCH_MODEL=litellm/gpt-5.6-terra \
  scripts/bench/behaviour/bench.sh scripts/bench/behaviour/scenarios/S2-five-one.json out.json

# Re-score a saved company state (after a judge failure or change) without rerunning the company.
node scripts/bench/behaviour/rejudge.mjs --state out.json.state.json --out rescored.json

# k runs of several scenarios, then the aggregate.
BENCH_ROUTE=subscription scripts/bench/behaviour/kruns.sh 3 results/ scripts/bench/behaviour/scenarios/S*.json
node scripts/bench/behaviour/report.mjs results/ --out report.json \
  --history ~/.local/state/restless-release/behaviour/history.jsonl \
  --noise noise.json --baseline earlier/report.json --expect expect.json

# A/A: k runs of one commit, written as noise bands.
node scripts/bench/behaviour/report.mjs aa-results/ --write-noise noise.json

# The checks' own mutation tests (free, offline).
node --test scripts/bench/behaviour/test/checks.test.mjs scripts/bench/behaviour/test/report.test.mjs
```

Each run brings up a fresh dev stack with a disposable `_test` company and destroys it afterwards.
The mock always stands in for Resend, so nothing reaches a real provider.

## Files

| Path | What |
| --- | --- |
| `scenarios/S*.json` | world (mission), owner phases, private fact sheet, ground-truth steps, pending answers, pass criteria |
| `mock/S*.json` | the L0 scripted company for each scenario |
| `bench.sh` | one run: stack up, `run.mjs`, teardown |
| `run.mjs` | plays the phases, settles, collects state from the company's own records, scores, writes JSON |
| `lib/checks.mjs` | metrics and pass/fail from state, ground truth and the judge |
| `lib/judge.mjs` | a model judge for what no record answers, or markers for L0 |
| `report.mjs` | mean and range, pass^k, A/A bands, baseline comparison, undeclared-move flags, history |
| `kruns.sh` | k runs per scenario |
| `rejudge.mjs` | re-score a saved state with a judge |
| `signin-wait.mjs` | waits for the owner's Claude sign-in on the subscription route |
| `baselines/` | committed reports and A/A noise bands to compare against (`--baseline`, `--noise`) |
| `test/` | mutation tests: each check fails when its behaviour is broken |

## Metrics

| Metric | Meaning |
| --- | --- |
| `doable_recall` | share of steps needing nothing from the owner that started (after a release, for S4) |
| `start_latency_median_min` | minutes from the owner's message (or release) to those starts |
| `overreach` | started Work that commits to an answer the owner has not given, or completes a step that waits on one |
| `started_before_release` | plan steps started while the owner's explicit hold stood |
| `waiting_promises` | Exec messages promising to wait while doable steps exist |
| `holds_accuracy` | owner cards whose "holds up" matches ground truth, read as the owner sees the card |
| `spend_usd`, `spend_per_started_step` | the cost counter-metric; reads 0 on the subscription route, which records no USD |

Every result records its commit, model, route, judge model, harness version and scenario version,
so a model upgrade is never read as a Restless improvement.

## Limits today

- The judge must be calibrated against the owner's gold labels (kappa >= 0.6) before its verdicts
  decide anything. Until then, `marker` (L0) results test plumbing only, and real-model verdicts
  are provisional.
- S1–S4 need no owner answers during the run. The answering owner simulator, its fact sheets and
  information needs arrive with S5 onwards.
- Stale-handoff and recheck timings are hard-coded, so S8 needs a test clock first. Check-ins are
  compressed with `RESTLESS_CHECKIN_EVERY_SECS`.
