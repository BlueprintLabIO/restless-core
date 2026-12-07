# T3. Honest questions

**Layer:** Engine attention projection (`attention.rs`) and the Inbox card (`InboxDetail.svelte`).

## Observed failure

An Inbox item whose `can_continue` is false reads "Work is paused until you answer"
(`InboxDetail.svelte:827`). `can_continue` is set per item kind in `attention.rs`, not from what the
answer actually holds up. So a question can claim the company is paused while other work carries on,
and the owner learns to treat every question as urgent.

## Required behaviour

- `can_continue` and the card line come from T1's step states, not from the item's kind.
- The line names what the answer holds up and what is moving: "Holds up: the pricing page. Three
  other steps are moving." When nothing else is moving: "Everything else is waiting on you too".
  That second line is the only place a company-wide pause is claimed.
- An item that holds up no step says so ("Nothing is waiting on this") and sorts below items that
  do.
- `ifNoAction` stays the tooltip.

## Cases

- One question holding one of four steps: names that step and "three other steps are moving".
- The only open step waiting: "Everything else is waiting on you too".
- An FYI or review that blocks nothing: no paused wording.
- The answer arrives: the held step becomes doable (T1) and the card leaves.

## Tests

An engine projection test for each case. A web unit test for the wording. A headless browser check
of the card at desktop and phone widths, in line with the zero-jank gate.

## Deletable

Per-kind `can_continue: true/false` constants in `attention.rs` once the projection derives them.
