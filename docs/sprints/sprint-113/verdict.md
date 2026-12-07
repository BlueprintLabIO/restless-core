# T4. Evidence ladder and verdict

**Layer:** Engine (skill guidance, review target, independent critic Work).

## Problem

An AI verdict reads equally confident whether it rests on a blog post or on forty paid pre-orders.
Exec has also agreed with whatever position the owner took (Nov usage review). A verdict without
evidence levels or fixed kill lines will tell the owner what they hope to hear.

## Required behaviour

- **The evidence ladder.** Every prerequisite records the highest level its evidence reached:
  1. opinion or assumption;
  2. desk research (published data, competitor material);
  3. what people say (interviews, surveys);
  4. what people do (sign-ups, clicks, usage);
  5. money (deposits, pre-orders, paid pilots).
- **The verdict** is a rendered document delivered as an `owner_judgement` handoff:
  - go, pivot or stop, in one line, with the reason;
  - each prerequisite marked supported, unclear or failing, with its evidence level and links;
  - **the odds as a range**, anchored on a stated base rate for comparable ventures and adjusted by
    the evidence, with the reasoning shown, never a bare single number;
  - the strongest differentiation angle found, and why;
  - what would change the answer, and the cheapest next test of the biggest remaining unknown, with
    its cost;
  - a plain statement of which conclusions rest only on desk research.
- **Kill lines are not moved.** A result that crosses a kill line fails that prerequisite. Changing
  a kill line after results is recorded and shown in the verdict.
- **An independent pre-mortem.** A critic that did not build the case gets the map and evidence and
  answers "how does this idea die?". Its strongest objection appears in the verdict, whether or not
  the lead agrees.

## Tests

- A scripted-model check that the verdict has each element.
- A test that a moved kill line is shown.
- The real quality test is the owner's judgement in T6.
