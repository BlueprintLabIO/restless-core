# Owner interaction: the company does the harness work

Status: design, 20 November 2026. Nothing here is built yet unless a section says so. Stories
US-399 to US-411 in [`docs/stories/README.md`](../stories/README.md) carry the checks.

## Why Restless feels like a worse Claude today

Used as a chat, Restless competes with a single coding agent on that agent's own ground, and it
loses: Exec hands work to a lead, the lead to Staff, and every hop adds time while the owner sees
less of the work than in a terminal. A good model cannot fix that, because the problem is not how
well the model answers. It is how much of the running of the work the owner still does by hand.

Working with one agent, the owner does five jobs besides saying what they want:

| Job the owner does | What it looks like |
| --- | --- |
| Scheduler | asks "progress?", chases slow runs, keeps track of what is running where |
| Verifier | re-tests every "fixed", finds the bug still there or back again |
| Memory | repeats corrections, restates the goal after the agent drifts |
| Planner | splits a big mandate into diagnose, plan, approve, build |
| Brake and router | stops overreach, picks which agent or model fits the job |

A company of agents costs more than one agent. It pays only when each layer takes one of these jobs
off the owner. That is the test for every feature below, and it does not depend on how good the
models are: even a perfect model leaves the owner scheduling, checking and remembering unless the
harness does it.

## Evidence: the owner's own records

The owner's 20 November report on ten months of their Claude Code and Codex use (21,091 prompts,
17,884 sessions, 3,398 messages coded for intent, kappa 0.87) gives the baseline. The findings are
associations in one person's records, not experiments.

| Finding | Job it shows | Design below |
| --- | --- | --- |
| A fix that did not hold was the main cause in 32 of 79 high-friction sessions | Verifier | D2 |
| An outcome with no method ("fix all root causes properly") is 1.8 times as likely to be redirected | Planner | D1 |
| After one redirect another is 3.9 times as likely | Memory | D3 |
| A screenshot attached cut the odds of a redirect to 0.32 | Verifier | D1, D2 |
| Status checks rose from 2% of prompts to about 8%; "progress?" typed 609 times | Scheduler | D4 |
| Half of agent time now has two or more agents running | Scheduler | D4 |
| Owner works weekdays 09:00 to 18:00 (0.5% of prompts at weekends); agents run around the clock | Scheduler | D4, D5 |
| Overreach: coding before asked, going on after "stop coding", over-engineering | Brake | D6 |
| Adviser-style models suit investigation; correction-heavy sessions sat with one model | Router | D6 |
| Short prompts (median 10 to 13 words) work; longer openers did not reduce follow-ups | all | P1 |

## Principles

- **P1. A short prompt in, a contract out.** The owner keeps writing ten words. The company expands
  them into a contract the owner can read in a glance. Asking the owner to write more is a failure.
- **P2. Done is a proven state, not a claim.** Work closes on evidence that matches its contract,
  checked by an agent other than the one that did it.
- **P3. The owner's attention is the budget.** The company pushes when something changes. Status is
  always on screen without a model turn. Everything else waits for one digest.
- **P4. Every owner signal is measured and changes the company.** A redirect, a status check, a fix
  sent back: each is an event, counted per company, that triggers a lesson or a self-review. This is
  the "enough new usage data" signal of the self-evolving company.
- **P5. The harness enforces modes; prompts do not.** "Look, don't touch" is a permission on the
  Work, not a sentence the model must remember.
- **P6. The owner can always take the wheel.** Stop is instant and total. A plan can be changed
  mid-flight by replying to it.
- **P7. Use what one chat cannot do.** Independent checkers, parallel attempts, a night shift,
  memory across months. Where the company adds nothing a single agent lacks, it should get out of
  the way.

## Designs

### D1. Every piece of Work has a contract

Today a Goal has `done_when` (migration 0083) and Work has a title and brief. Change: Exec turns each
owner request into a contract shown on the Work and in chat, in four lines:

- **Outcome:** what will be true.
- **Done when:** the check that proves it (a reproduction, a page that loads, a number).
- **Proof shown:** what the owner will see at the end (screenshot, log, link, before and after).
- **ETA and checkpoints:** when it should land and when the owner hears about it.

How the request is worded decides what happens next:

- A plain instruction ("rename the button to Save") runs at once. The contract is visible but needs
  no approval.
- An outcome with no method ("make onboarding not suck", "fix all the stuck jobs") first gets a
  **plan card**: Exec's diagnosis in a few lines, the plan, and the contract. One tap approves it;
  any reply changes it. Staff do not start building before the plan is approved. A "look and
  report" request needs no plan card, because it changes nothing.

Measure: redirects per outcome-only request, against the owner's 1.8 times baseline.

### D2. Proof of done, checked by someone else

Today a lead's own inspection can close Work, and the owner can send it back (`reopen_work`).
Change:

- Work cannot close without evidence that matches its contract's "done when". For a bug that means
  the failure reproduced before the change and the same check passing after it, in the real
  environment (the company computer, the live page, the real data), not only a unit test.
- A **checker** that did not do the work runs the check from a fresh context and tries to break the
  claim. The lead's inspection stays the default for small Work; the checker is required for anything
  the owner reported as broken and for anything sent back once.
- The owner's card shows the proof first, the summary second.
- **Probation:** a fixed bug's check re-runs later on its own (after the next release, or the next
  day). If it fails, the Work reopens by itself, the owner is told in one line, and it counts against
  the lead on the scorecard.
- After one failed fix, the lead may try two different approaches in parallel and let the checker
  pick by evidence (P7), within the three-heavy-agent limit.

Measure: Work reopened by the owner or by probation, and owner messages saying "still broken".

### D3. Exec knows what kind of message it got

Each owner message is classified as one of: instruction, outcome-only request, question or "why",
redirect or correction, status check, approval, stop. A cheap model or rules can do it; the class is
stored on the message.

| Class | What the company does |
| --- | --- |
| Outcome-only request | plan card first (D1) |
| Question or "why" | investigate mode: read, run, report; no edits (D6) |
| Redirect | restate the goal in one line and confirm it; record a lesson in the same turn (exists, PR 746) |
| Second redirect in a row on the same Work | pause that Work, show the contract again with what changed, and ask for one decision instead of more piecemeal fixes |
| Status check | answer from the board without a model turn where possible; count it as a missed push (D4) |
| Stop | hard stop (D6) |

Measure: redirect runs, against the owner's 3.9 times baseline.

Built (step 1): labels come from Exec. Answering an owner message, Exec judges it against the
owner's standards (How the owner works, and the lessons) and puts the judgement on its reply, just
before the intent marker and never shown: `<!--restless-owner-turn:{"intents":[...],
"avoidable":"yes|partly|no","gap":"check|told|handoff|look|memory|dropped|misread|idle",
"couldHaveKnown":"...","repair":"...","repairLead":"<lead id>"}-->`. The runtime stores it on the
owner's message (migration 0126, `owner_intent_source = 'exec'`). On the owner's replay of 94 real
messages, fixed rules caught about 2 of 9 corrections and none of 5 status checks buried in longer
messages, while a model given the owner's standards agreed with hand labels (kappa 0.70). The fixed
rules in `restless-orgintel` (`owner_intent`) remain the fallback for a message Exec did not judge
(`owner_intent_source = 'rules'`). What the company does with each class is not built yet.

### D4. Push, a board, and a digest instead of "progress?"

Today Exec checks in about hourly while the owner is engaged (PR 752, US-398). Change:

- **Board:** every running Work shows its contract line, phase, latest evidence, ETA and next
  checkpoint, computed from state. Seeing status never costs a model turn.
- **Push on change:** the owner hears when Work lands with proof, reaches a checkpoint, is blocked on
  them, or its ETA slips. Nothing else interrupts.
- Check-ins shrink to what changed against the contracts since the last one, plus the open questions.
- **Owner hours:** learned from when the owner writes (and editable). Outside them only "blocked on
  you, and it matters today" can interrupt.
- **Morning digest** at the start of the owner's day: what landed overnight with proof, numbered
  decisions waiting, what is queued for today.

Measure: share of owner messages that are status checks, against the owner's 8% baseline. The goal
is near zero.

### D5. A night shift the owner queues

Superseded in part by the owner's 8 December decision (sprint 112): the company may start new
outcomes by itself, within its budget and the Authority Plane's approvals. The queue below remains
a way for the owner to add their own items. Near the end of the owner's hours Exec offers
a short list ("queue these for tonight?") with a finish line for each. They run within the spend
limit, with the same contracts and checks, and the results open the morning digest. Nothing that
needs the owner is started overnight.

### D6. Modes, a real stop, and models by role

- **Modes on Work:** investigate (read and run, no edits), plan, build, check. Enforced by the tools
  each agent is given in that mode, so "don't code" cannot be forgotten.
- **Stop:** "stop" from the owner ends every running turn on that Work within seconds, keeps its
  state, and says what was in flight. Resume is one reply.
- **Models by role:** the company picks the model for investigate, build and check from its own
  results (corrections and reopened Work per model per role) instead of one model for everything.

### D7. The company measures its owner's friction

The Team results page gains the owner-side numbers from the report, per company: status-check
share, redirects per outcome-only request, redirect runs, reopened Work, owner messages per landed
outcome. Self-review triggers when one of them moves past its baseline, so the company changes
itself on the owner's real signal, not on a clock. Lessons that repeat become a short operator
profile the owner can read and edit (hours, how they like to be asked, "never code before asked").

Built (step 1): the numbers over a rolling week, on Team results and in `restless org scorecard`,
preferring Exec's labels: the share of messages that could have been spared the owner and the
commonest gaps with the repair taken. The review trigger fires on at least 3 avoidable in the
owner's last 10 messages, the same gap twice in the week, or any reopened Work, each only on
something new since the last review; the review hands each repair to the lead who owns it as Work.
Until Exec has judged 5 messages in the week, the rules' triggers stand in (status checks above
8%, redirect runs above the owner's baseline). The operator profile is not built.

## How we will know it is better than one agent

The baseline is the owner's own Claude Code record above. Restless is at the next level when, on the
owner's own companies, it beats that record: fewer status checks, fewer redirects after big asks,
fewer fixes that come back, fewer owner messages per thing that landed.

Order of work:

1. Classify and count first (D3 classification, D7 numbers). It is cheap and gives a Restless
   baseline within a week, so every later change can be shown to move a number.
2. Proof of done with a checker and probation (D2): the largest single source of friction.
3. Contracts and the plan card (D1), then redirect handling (D3).
4. Board, push, owner hours and digest (D4); check-ins become deltas.
5. Modes and stop (D6), then the night shift (D5) and models by role.

Before each step: look for prior art and check the idea against this company's own data, per the
research-first rule. Open questions for the owner: whether every outcome-only request needs a plan
card or only larger ones; whether owner hours are learned or set; how much extra spend an
independent checker may cost.

## What the local tests showed (20 to 21 November)

Tested offline on the owner's own history before anything went into the harness:

- **Replay of 94 real owner messages.** 44 were at least partly avoidable. Main gaps: "done" that was
  not checked, not telling the owner, handing the owner work. Fixed phrase rules caught about 2 of 9
  corrections, so labels now come from Exec's judgement in context (PR 764). A judge given a one-page
  owner profile agreed with hand labels far better (kappa 0.70) than one without (0.45 to 0.56).
- **Predicting the owner's next message from the agent's words.** It spotted about half the turns
  that drew a follow-up, but got the content right only 3 times in 44. What the owner complains about
  comes from looking at the result, not from the agent's text.
- **Eight seeded tasks rebuilt from real misses.** A self-check before reporting changed nothing
  (7 of 8 needed a follow-up either way). A separate reviewer that read only the owner's standards,
  the ask, the result and the draft cut follow-ups to 2 of 8, at about 3 times the tokens. Caveat:
  the reviewer and the judge shared one model and one profile (LLM_CURE frame 4), so the owner's own
  labels must confirm it.

## Getting to 10 out of 10

Each area has a bar that can be measured, per LLM_CURE ("citations, not justifications").

| Area | 10 out of 10 means |
|---|---|
| Judgement, not rules | No function turns content into a decision except a model call; the judgement helper is easier than a keyword rule; a standing review flags `contains()`, keyword lists and thresholds over text. |
| Proof, not claims | Every "done" carries something observed; fixed bugs re-check themselves later; owner send-backs trend to near zero. |
| Independent checks | Every judged check buys independence: a different model, withheld reasoning, or an adversarial brief. Each check's disagreement rate is tracked; a check that never disagrees is retired. |
| Purge | After each run, code paths no company used are deleted; a fresh-context "half the machinery" pass runs regularly. |
| Unknown stays unknown | Every "could not tell" is a type, never a silent zero or pass. |
| Self-evolution from owner signal | Every repair has a before and after number; a repeated gap must stop repeating; a repair that does not help is undone. |
| Proactiveness | See D8. |
| Asking well | See D9. |

### D8. Proactive: what the owner will need, and what they do not know to ask

Personal agents such as Meta's Muse (September 2026) keep goals and memory, work in the background and
come back when conditions change; Instinct works inside the apps the owner already uses. The lesson
for Restless: watch the world, act where the work already lives, and keep every proactive act visible
and undoable. Reported overreach (an agent reading private messages unasked) shows the limit matters as
much as the feature.

- **Anticipation.** Each company holds standing goals and watches real signals (its metrics, inbox,
  calendar, deadlines, deploys, spend, customers). When one moves, it takes the next step and tells
  the owner afterwards. The owner model is learned from Exec's message judgements and tested against
  what the owner actually sends back, never against the same model's opinion. Measure: share of owner
  asks that were already done or drafted when asked.
- **Unknown unknowns.** A scout role asks what would surprise the owner in a week: risks (expiring keys
  and certificates, cost spikes, a customer going quiet, a vulnerable dependency, a competitor's move)
  and openings. It compares what the world shows with what the owner seems to believe (their messages,
  the charter). It keeps to an attention budget of about one item a day, each with what changed, why
  it matters and the step already taken. Measure: items the owner acts on or keeps, and false alarms.
- **Limits.** Proactive acts stay inside granted permissions, with a visible log and Undo. A new source
  of the owner's data is read only after asking once.

### D9. Ask once, and well

One decision queue for the owner: questions are batched, each carries a default and a deadline, and
each arrives at a moment the owner is likely present (learned owner hours, D4). Reversible items go
ahead on their default when the deadline passes; irreversible ones never do. A step only the owner can
take (an unlock, a login) is asked for with the exact action and the time it will be needed, not
re-armed silently until the owner notices.

### Order of work after the local tests

1. The handover review from D2 with independence built in (the only mechanism with evidence so far).
2. Asking well (D9).
3. Anticipation from real signals (D8).
4. The scout (D8).
5. A benchmark against other harnesses: the same real tasks through Claude Code, Codex and Restless,
   counting owner interventions per landed outcome and useful surprises surfaced.

Each step goes offline replay, then local seeded tasks, then a real model on one of the owner's
companies, then the product. Two inputs no design can replace: runs with a real model, and the owner's
own labels (a 20-message spot-check, then a 5-item weekly check).
