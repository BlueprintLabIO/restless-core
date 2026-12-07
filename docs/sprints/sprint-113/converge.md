# T5. Converge, don't sprawl

**Layer:** Engine (skill guidance), OrgIntel (existing budgets and spend accounting).

## Problem

Research has no natural end. `orgintel.md` §3.2 already warns that "an expanding swarm of
unresolved branches is failure". Without ordering and stop rules, a map becomes a month of desk
research.

## Required behaviour

- **Order by what a question would change.** Each question states how the decision would differ if
  it came back false. Questions that could kill the idea cheaply go first. For a marketplace, that
  is usually regulation and supply economics before branding or app features.
- **Every question has a budget** in money, model spend and calendar time. A question that runs
  out reports what it found and its evidence level, and asks for more only with a reason.
- **Stop when the decision is clear.** Once the verdict would not change whatever the remaining
  open questions return, they are closed as "not needed", with that reason in the map.
- **Slow steps on the critical path are visible.** Interviews take days and licences can take
  months. The map shows which slow steps gate the verdict, and per-step blocking (sprint 112) keeps
  everything else moving while they run.
- **Re-plan on evidence.** A failed prerequisite triggers pivot thinking, not just a stop: is there
  a nearby version of the purpose where it holds?

## Tests

- A scripted-model scenario: an early kill-line failure closes the dependent questions as
  "not needed" and produces a stop or pivot verdict, with no further spend.
- T6 records total spend and time against the budgets.
