# T5. Resume on observation

**Layer:** Engine (`block_recheck.rs`, Runtime observation of the company browser and vault).

## Observed failure

The owner typed "try now" (7 times in Claude Code and repeatedly in Restless) or "signed in" to
restart blocked Work. On main, account and app requests resolve by observation. Sign-in, MFA and
CAPTCHA handoffs still need the waiting agent to spend a turn noticing. Work blocked as
`[credential]` or `[quota]` is excluded from rechecks entirely (`orgintel/block_recheck.rs`) and
only gets a stalled card. `resume_condition` is text that nothing evaluates.

## Required behaviour

- **Sign-in:** when the owner finishes a prepared browser step (the viewer closes, or the site's
  session cookie appears in the company's browser profile), the Runtime checks the profile for that
  site. If it is signed in, it resolves the handoff and makes the Work doable (T1), with no model
  call.
- **Saved key:** when a vault secret is saved under the name a `[credential]` blocker names, that
  Work becomes doable and its successor Attempt starts.
- **Quota:** a `[quota]` blocker with a known reset time resumes at that time.
- Anything the Runtime cannot observe keeps today's agent recheck with backoff.
- The owner is never asked to report completion of something the system can observe.

## Cases

- Prepared Google sign-in: the owner signs in and closes the viewer; Work resumes within a minute
  with no owner message.
- Key saved under the exact requested name: resumes. Saved under a different name: no resume, and
  the card says which name is needed.
- A sign-in that failed (still on the login page): the handoff stays open and its brief says the
  sign-in did not complete.

## Tests

An engine test with a fixture profile and fixture vault for each case. One real-browser check on a
`_test` company, with a local test site that sets a session cookie.

## Deletable

Agent recheck turns for observable conditions (count before and after in T6).
