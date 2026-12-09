---
id: budget
component: budget
domain: paid-ads
summary: Allocate to marginal return, pace deliberately, and measure increment not attributed conversions.
load_when: Setting budgets, pacing spend, or a campaign spends in full but misses its target — "I'm spending money and getting nothing".
bends_when: the channel split is already committed — the lever is pacing inside the channel, not reallocation across them
sources: [meta-ads, google-ads, solutions8]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**The next pound is the decision, not the average.** Average ROAS describes past spend including saturated inventory, so a high average can sit on a campaign with no room to grow. → Allocate by marginal return.

**Daily edits turn a signal into noise.** The optimiser needs a stable window to learn, so a budget changed each day is never judged on its own results. → Hold the budget steady for the platform's stated window.

**Attributed conversions include buyers who would have come anyway.** The platform cannot see the counterfactual, so its number overstates what the spend caused. → Test incrementality on the largest channel.

**Capped and constrained need opposite fixes.** A campaign spending in full but missing its target lacks room; one spending little at a good CPA lacks delivery. → Read the spend pattern before reallocating.

## What good looks like

Budget moves toward the campaigns whose next pound returns the most, spend is paced against a plan, and
the question "would these sales have happened anyway" has been tested rather than assumed.

## How to

1. **Allocate at the margin.** Look at what the next £1,000 in each campaign would return, not at average
   ROAS. A high-performing campaign with a small ceiling and a middling one with room to grow are not
   ranked by their dashboards.
2. **Give the system seven days of stable budget.** Meta's guidance is that ads need roughly a week to
   optimise. Daily budget edits restart the process and turn a signal into noise.
3. **Pace against a plan, not a panic.** Compare spend-to-date with the planned curve. Underspend at
   month end means the budget was too tight or the audience too narrow; overspend early means the pace
   was not controlled.
4. **Separate capped from inefficient.** A campaign that spends in full but misses its target is capped
   by reach or budget; one that spends little at a good CPA is constrained. The two need opposite fixes.
5. **Measure incrementality.** Platform-attributed conversions include people who would have bought
   anyway. Use a holdout, a geo split, or a conversion lift test on a quarterly cadence — the number
   that matters is the sales that would not have happened without the spend.
6. **Keep a fixed test budget.** Protect a small share for experiments so the optimisation work never
   consumes all the learning.

## Worked example

```
Campaign      Spend   Attributed ROAS   Marginal ROAS (last +£5k)
Brand           £8k        8.0                   1.1
Prospecting    £22k       2.4                   3.0
Retargeting     £5k       5.0                   1.4

Move the next £5k to prospecting despite its lower average ROAS:
the brand campaign has saturated, so its attributed number is
mostly demand it did not create.
```

Average ROAS would have moved the money the wrong way.

## Variations

- **Small budgets** — concentrate rather than spread. One well-funded campaign beats four that never
  leave learning.
- **Seasonality** — pace to the peak. A flat monthly budget wastes money in quiet weeks and caps the
  weeks that matter.
- **Offline conversion** — send the qualified or closed outcome back to the platform. Without it, the
  optimiser chases cheap leads.
- **Consent and privacy** — modelled conversions fill gaps but carry uncertainty. Treat the platform
  number as an estimate and keep the incrementality test.

## Where this bends

Assumes budget can move between channels. Where the split is a prior commitment, the available lever is pacing
inside the channel, and a marginal-return analysis argues with a decision already made. `solutions8`

## Signals you got it wrong

- Budget was reallocated on average ROAS alone.
- Daily edits reset a campaign that needed seven days.
- A full-spend campaign was described as inefficient.
- Nobody has tested whether the attributed conversions were incremental.
