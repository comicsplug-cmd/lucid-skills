---
id: appetite
component: appetite
domain: product-management
summary: Fix the time and let scope move; an estimate that can grow is not a plan.
load_when: A project is running long, or scope is being negotiated before work starts — "this project has been going for months".
bends_when: the scope is fixed by an obligation — a migration or a compliance deadline — and only the time can move, which is the opposite trade
sources: [shape-up]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**A budget converts predicting into designing.** Asking how long work will take invites a guess that grows to fit the work; asking how much it is worth caps the work first and forces scope to be designed down to it. → Fix the appetite before shaping and treat the cut list as the output of shaping.

**An unsolved unknown is an overrun already scheduled.** The risky part discovered in week five cannot be cut in week five without losing the cycle, because the shape assumed it was solved. → Close the rabbit holes before betting or mark the project not ready.

**A circuit breaker with a default extension is not a circuit breaker.** Once a missed cycle automatically earns another, the appetite stops being a constraint and becomes a forecast, so the cut decision is never taken. → Return unfinished work to shaping with what was learned instead of rolling it forward.

**An obligation can reverse which variable is free.** Where scope and deadline are both fixed, time or quality is what actually moves, and calling the appetite a promise misdescribes what the team controls. → Name which variable the obligation fixes and state which one will move before committing.

## What good looks like

The time is a constraint and the scope is the variable. A project that does not fit is cut down to
fit, not extended until it does — and that decision is made before the work starts, not in week five.

## How to

1. **Set an appetite, not an estimate.** Ask how much this idea is worth spending — six weeks, two
   weeks, a day. Shaping then means designing a solution that fits that budget, which is a different
   and more productive activity than predicting how long a fixed design will take.
2. **Cut scope, never time.** The classic failure is a fixed scope with a growing deadline. Fixing
   time and letting scope move keeps the cost knowable and forces the trade-off into the open.
3. **Shape to the right abstraction.** Concrete enough that the team knows what to build, abstract
   enough that they solve the details. Breadboards (places, affordances, connections, no visuals) and
   fat-marker sketches exist to hold that level deliberately.
4. **Resolve rabbit holes before committing.** Shaping ends with the open questions closed. Handing a
   team a project with an unsolved unknown is handing them the overrun.
5. **Apply the circuit breaker.** If it does not ship in the cycle, it does not get an extension by
   default. Unexplored work goes back to shaping with what was learned. This is the rule that makes
   the rest real.
6. **Let the team cut.** They see the work; give them the appetite and the boundary and let them
   decide what the last 20% contains.

## Worked example

```
Appetite: 2 weeks. Not "estimated at 2 weeks".

Shaped:   list view, filter by status, export CSV.
          Out: saved filters, column picker, bulk edit.

Week 1:   CSV export turns out to need a job queue for large accounts.
          Rabbit hole, found in shaping? No — so:
          cut to export-current-page, note the limitation in the UI,
          ship inside the appetite.
```

The cut is a product decision made with information the shaping missed, taken by the people closest to
it, inside a budget that did not move.

## Variations

- **Fixed-date launches** — the appetite is externally set. That makes scope the only lever, so decide
  the cut list before starting rather than at the end.
- **Discovery work** — an appetite still applies: two weeks to answer the question, then decide. Open-
  ended research has the same failure mode as open-ended building.
- **Maintenance and bugs** — reserve a fixed share of each cycle rather than scoring individual bugs;
  the interrupt stream is not shapable.
- **Very small teams** — shorter cycles. The mechanism is the cap, not the number six.

## Where this bends

Assumes scope can move. A migration or a deadline fixes scope, so time or quality moves instead, and appetite reads as a promise. `shape-up`

## Signals you got it wrong

- Every project is "80% done" for a month.
- The first status report contains a new date.
- Nobody can say what was cut to hit the date.
- The team learned the risky part in week five.
