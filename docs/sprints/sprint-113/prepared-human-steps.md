# T3. Prepared human steps

**Layer:** Engine (handoff preparation, existing `owner_judgement` and human-step handoffs),
Authority Plane (any contact with outside people or spend).

## Problem

When a plan does name a human step, it usually hands the owner the whole job: "go interview some
customers". That breaks Restless's rule of bringing the prepared last mile to the owner, never the
surrounding workflow as instructions.

## Required behaviour

A human step arrives as a ready-to-run pack. For a customer interview study that means:

- the question it answers and the kill line (from T1);
- a screener: who qualifies and who does not;
- a recruiting list or channel, with drafted outreach messages;
- the interview script, with open questions that test behaviour, not hypotheticals;
- proposed time slots, or a booking link where one is connected;
- how the answers will be read, decided in advance (what counts as "would switch").

The owner does only the irreducible part: approve the outreach and spend, take the calls if their
voice is needed, or run the study in their own account. The company then reads the transcripts or
results and records the evidence level reached (T4).

The same pattern applies to demand tests (a landing page and the ad spend to approve), licensing
(the forms filled, the fee to approve) and expert advice (the brief and the questions to send).

- Contact with outside people, publishing and spend are external effects: they go through the
  Authority Plane's approvals, unchanged.
- A pack is an owner handoff with an observable resume condition (results present, call happened),
  so sprint 112 T5 can resume the next step without a nudge.

## Tests

- A scripted-model scenario: a map with one outside-people step produces a handoff whose prepared
  state contains each pack element.
- In T6, the owner judges whether the pack is ready to run as is.
