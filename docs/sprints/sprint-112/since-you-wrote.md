# T4. Since you last wrote

**Layer:** Engine (Exec context snapshot) and the existing check-in.

## Observed failure

"progress?" was the owner's most common message to Restless (18 exact, 24 with variants, 5 Oct to
10 Nov). In Reno, 171 Attempts ran between two owner messages 48 hours apart. Today Exec's context
holds open Work only (`context.rs`, up to 40 items), with no list of what finished, failed or got
stuck since the owner last wrote. The first check-in after the owner returns comes an hour later
(`checkin.rs`).

## Required behaviour

- Exec's snapshot gains **Since you last wrote**, computed without a model call: Work that landed
  (with its artifact link), failed, or became blocked since the owner's last message, and steps
  started since then. It reuses the check-in's existing landed and stuck queries.
- **"progress?" is answered from that list** in one short reply, with links. It does not trigger
  a fresh investigation.
- **The owner returning** (first owner message, or the first Inbox open, after at least the
  check-in gap) gets that delta in Exec's first reply, unasked, ahead of anything else Exec has to
  say.
- The hourly check-in becomes this delta since the last check-in. It is not posted when the delta
  is empty, which keeps the existing "never post into silence" rule.

## Cases

- Owner away 48 hours with 12 landed and 2 blocked: the first reply leads with what landed, links
  the artifacts, and names the two blocked steps and what each waits on (T1).
- Nothing changed: no unasked status message.
- Owner asks "progress?" twice in an hour: the second answer covers only what changed since the
  first.

## Tests

An engine unit test for the snapshot section. A Postgres scenario for the since-last-message
boundary. T6 measures the status-check share on the live run.

## Deletable

Duplicate status phrasing in the check-in prompt once it renders the shared delta.
