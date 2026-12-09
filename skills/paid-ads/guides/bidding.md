---
id: bidding
component: bidding
domain: paid-ads
summary: Pick the bid strategy that matches the signal you actually have, then leave it alone.
load_when: Choosing a bid strategy, or a campaign is stuck in learning or missing target — "my ads stopped spending".
bends_when: conversion volume is too low for the algorithm to learn — automated bidding spends the budget on noise, and manual or maximise-clicks is the honest choice
sources: [google-ads, meta-ads, solutions8, foxwell]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**The optimiser buys exactly the event you send it.** A page view passed off as a conversion produces cheap page views and no revenue, because the algorithm has no other objective to serve. → Fix the signal before choosing the strategy.

**A target is a prediction, not a wish.** A number derived from a desired margin is not reachable from the observed auction, so the system spends the budget failing to meet it. → Set the target from observed CPA or ROAS and move in steps.

**Every change restarts the learning window.** Changing bid, budget and audience together destroys the signal that would tell you which one worked. → Bundle changes, then leave the campaign alone for the stated window.

**A full-spend miss is a different disease from an inefficient campaign.** A capped campaign has already spent its ceiling, so asking the bid to work harder asks it to win the same auction for less. → Diagnose reach and budget before touching the bid.

## What good looks like

The bid strategy matches a conversion the business can actually measure, the target is set from
observed economics rather than ambition, and changes are made slowly enough for the system to learn.

## How to

1. **Fix conversion tracking before bidding.** Automated bidding optimises toward the event you send it.
   If the event is a page view rather than a purchase, it will buy page views efficiently and the
   business will see no revenue.
2. **Choose the signal by what matters.** Maximise clicks for traffic, target CPA when conversion cost
   is the constraint, target ROAS when conversion value varies and is measured. A uniform-value product
   does not need ROAS.
3. **Set the target from evidence.** Start at the current observed CPA or ROAS, then move in steps. A
   target invented from a desired margin fails because it is not a prediction the system can meet.
4. **Expect a learning period.** Changing the target, the budget, or the audience restarts it. Bundle
   changes and allow the platform's stated window — Meta advises roughly seven days — before judging.
5. **Do not fight the auction by hand.** A bid strategy that misses target because the audience is too
   small is an audience problem. Lowering the target asks the system to win the same auction for less.
6. **Watch for budget constraint as a separate diagnosis.** A campaign that spends its full budget every
   day and misses target is capped, not inefficient. The fix is budget or reach, not the bid.

## Worked example

```
Observation   target CPA £30, actual £52, spend 100% of budget daily.
Wrong fix     lower target to £20 to "force efficiency".
Diagnosis     budget-constrained: the auction is already capped.
Right fix     raise budget 20% and widen audience; keep target £30.
Next          if CPA then falls to £38, tighten creative and audience
              before touching the bid again.
```

Each intervention changes one thing and is allowed a learning window.

## Variations

- **Low conversion volume** — automated strategies need signal. Start with a broader event, or pool
  data across similar campaigns, then move to the business event.
- **High-value B2B** — optimise for qualified lead, not raw lead, if the business can send that signal
  back. Send it with enough volume to matter.
- **Seasonal businesses** — targets set in a quiet month fail in a peak month. Adjust before the season,
  not during it.
- **Manual bidding** — still right for a small, tightly defined campaign where the platform has no
  useful signal. Document why, since the default assumption should be otherwise.

## Where this bends

Assumes enough conversions to learn from. Below a few dozen a month the automated strategy has no signal and
spends on noise; manual bidding or maximise-clicks is honest until volume exists. `foxwell`

## Signals you got it wrong

- The conversion event is not tied to revenue or a qualified outcome.
- The target was chosen from a slide, not from observed data.
- Bid, budget and audience all changed in the same week.
- A full-spend campaign was diagnosed as inefficient rather than capped.
