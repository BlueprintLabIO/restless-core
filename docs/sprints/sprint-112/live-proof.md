# T6. Final bench run

The runs below are bench scenarios on T0's harness ([evals.md](evals.md)): S1 is test 1, and the
five-day scenario covers S5 and S7–S8. Measures and cleanup follow T0. This file keeps the scenario
detail.

**Layer:** Evaluation (`docs/specs/evaluation-dogfood.md`). `_test` companies only. Never run a
simulated capability against a live company.

## Why

The November mechanisms (US-385 to US-398) are on main but mostly "not yet run on a live company".
Test 1 showed that the real model ignored a prompt that read correctly. Only a run settles whether
this sprint works.

## Runs

- **Baseline, before T1 lands:** the test 1 scenario on the same exact model route the owner uses,
  in a fresh `_test` company. Record every Exec message, every step, and when each step started.
- **Final, after T1 to T5:** the same scenario, model route and seed.
- **Five-day scenario:** a scripted owner who writes on weekday working hours only, says
  "flat out today" once, answers one question late and never asks for status. It includes one
  prepared sign-in, one missing key and one stale handoff. The November mechanisms are exercised
  here:
  - a stale handoff is withdrawn or re-raised on schedule;
  - an "Approved" in chat resolves the right Inbox item;
  - a correction becomes a lesson, and a repeat is counted;
  - blocked Work resumes after a sign-in and after a key is saved (T5).

## Measures

- Doable steps started without an owner nudge, and time from doable to started.
- Exec messages that promise to wait while any step is doable (target zero).
- Owner questions that name the step they hold up (target all).
- Status checks and "try now"-type messages the scripted owner needed (target zero).
- Model calls and spend per landed step, against the baseline, so taking charge is not bought with
  waste.

## Open checks carried in

Identify which Inbox item the November Resend "Approved" message failed to resolve. If it was a
`notifications` setting or an app request, it is still refused from chat today
(`exec_inbox.rs`); decide with the owner whether to allow it.

## Cleanup

Remove each `_test` company, its containers and volumes by exact name. Run
`restless-reap --check` before reporting.
