---
id: prioritisation
component: prioritisation
domain: product-management
summary: A score orders the list; it does not make the decision, and pretending otherwise is the failure.
load_when: Several worthwhile things compete for the same team, or a ranking is being defended — "everything is urgent".
bends_when: the items are not comparable — a reliability fix and a new market share no scale, and the ordering is an artefact of the weights
sources: [rice, shape-up]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**A score records a decision; it does not make one.** The arithmetic only propagates the inputs, and the judgment lives in which numbers were chosen, so a ranking that surprises everyone is evidence of a bad input rather than a bad model. → Make every input traceable to a measurement and record who chose it.

**A scale can only rank things that share it.** Reach in users and reach in teams cannot be divided by a common effort and still mean anything; the resulting order is a property of the units, not of the work. → Keep incomparable items on separate lists and move them by explicit override rather than by tuning a weight.

**Confidence is the honesty valve.** Hiding "we have no evidence" inside a point estimate removes the one place where uncertainty could be recorded, and the list then reads more certain than the team is. → Lower confidence where evidence is thin and treat 50% as the floor that means anything.

**An override is part of the ranking, not an exception to it.** Dependencies, contractual dates and table stakes reorder the list for reasons the score cannot express; leaving them implicit lets the score be cited for a decision it never made. → Write each override down with its reason and its date.

## What good looks like

A ranking whose inputs are visible, whose disagreements are about the inputs rather than the score,
and which may be overridden for a stated reason.

## How to

1. **Score the inputs, not the idea.** RICE is `(Reach x Impact x Confidence) / Effort`, with
   reach in people per period, impact on a fixed scale (3, 2, 1, 0.5, 0.25), confidence as
   100/80/50%, and effort in person-months. Fixed scales are the point: they stop the same idea
   scoring differently on different days.
2. **Make every input falsifiable.** "Reach 500/quarter" traces to a metric. An input nobody can check
   is a preference with a decimal point.
3. **Use confidence as the honesty valve.** It is where "we think this will be huge and have no
   evidence" gets recorded rather than hidden. 50% is the floor that means anything.
4. **Treat effort as a divisor, not a tiebreak.** Cheap-and-weak beating expensive-and-strong is
   usually right — but only if impact was estimated honestly.
5. **Record the overrides.** Dependencies, table stakes, and contractual commitments reorder the list. Write down which and why, or the score becomes a rumour that the decision
   happens elsewhere.
6. **Re-score after sorting.** If the top item is not what anyone expected, an input is wrong, not
   the model.

## Worked example

```
                    Reach/qtr  Impact  Conf   Effort  Score
saved templates        450       2     100%     1      900
bulk upload            450       3      80%     4      270
recurring schedule     180       3      50%     6       45
API access              60       2     100%     3       40
```

Templates win: schedule has the highest impact but half the confidence and six times the effort. If one account needs it, that is a commitment, not a priority — record it
as an override.

## Variations

- **Shape Up's appetite** — invert the question: not "how long will this take" but "how much is this
  worth spending". That caps effort by value rather than estimating it — cheaper, and harder to game.
- **Interrupt-driven teams** — score the interrupt stream too, or the ranking describes only the
  work you planned.
- **Platform and infrastructure** — reach is other teams, impact is their throughput. Score it in
  those terms or it loses to every customer-facing feature.
- **Regulatory deadlines** — not a priority question. A date is a constraint; ranking it against
  features implies it could lose.

## Where this bends

Assumes the items share a scale. A reliability fix and a new market do not; the order is a property of the weights. `rice`

## Signals you got it wrong

- Two people score the same item very differently and neither input is challenged.
- Everything has 100% confidence.
- The list is re-sorted weekly with no input changed.
- The top of the list is whatever the loudest person mentioned last.
