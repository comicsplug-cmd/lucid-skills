---
id: lifecycle-stages
component: lifecycle
domain: marketing
summary: Define activation as the first delivered value, then time each intervention to the drop-off you actually measured.
load_when: Designing onboarding or a retention programme — "signups are fine but nobody comes back in week two".
bends_when: the value is delivered outside the product — activation happens on a call or in a delivery, and the in-product event is only a proxy
sources: [lennys, reforge, ebi]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Activation is the value arriving, not an account being created.** A signup is a leading indicator that the product can still turn out to be worthless, so it cannot be the event a lifecycle optimises. → Define activation as the first delivered outcome.

**The predictive action is found, not chosen.** Week-one behaviour that correlates with week-eight retention is the lever; a feature tour that looks like progress may have no such correlation. → Correlate early actions with later retention and onboard toward that action.

**Averages hide the curve that matters.** Flat average retention can be a decaying cohort propped up by new growth, so it cannot tell you when users leave. → Read retention as cohort curves.

**A comparison to last month measures the season.** Without a holdout, a lifecycle message is credited with whatever else changed in the period. → Test against a holdout group.

## What good looks like

Each stage has one metric and one intervention, and each intervention is measured against a holdout rather than against last month. Activation is a delivered outcome, not a signup.

## How to

1. Define activation as the first moment the product delivers its value — the report sent, the first invoice paid, the first deployment. Signups are a leading indicator, not the event.
2. Find the predictive behaviour: correlate week-one actions with week-eight retention, then design onboarding to produce that action. Onboarding that tours features instead of producing the action is decoration.
3. Measure retention as cohort curves, not averages. A flat average usually hides a decaying curve propped up by new growth.
4. Time interventions to the observed drop-off — day 1, day 7, day 30 — rather than a fixed drip schedule written before the data existed.
5. Keep retention and resurrection separate. Retention is a product property; win-back is a campaign, and it cannot rescue a product that does not retain.
6. Test lifecycle messages against a holdout group. Comparing to the previous campaign measures the season, not the message.
7. Respect the 95/5 split: most buyers are not in market at any moment, so lifecycle marketing is mostly staying available and remembered rather than converting now.

## Worked example

```
activation   first report shared within 7 days
predictive   invited a teammate in week 1 → 3.1x week-8 retention
intervention in-product nudge at day 2 if no invite
measurement  holdout 10%, compared on week-8 retention
```

## Variations

- **Self-serve** lifecycles run on product events; **sales-led** ones run on human touchpoints and the handoff is the critical stage.
- **Usage-based products** need an activation event that recurs, or the first success is also the last.
- **B2B2C** has two lifecycles — the admin who buys and the end user who retains — and they need separate metrics.
- **Win-back** works once per customer; a second campaign to the same churned user costs more and converts less.

## Where this bends

Assumes value arrives in the product. Where it arrives on a call or in a delivery, the in-product event is a
proxy, and teams optimise the proxy until it stops tracking the thing. `lennys`

## Signals you got it wrong

- Activation defined as "created an account".
- Onboarding measured by completion rate rather than by the predictive action.
- Retention reported as a single average across all cohorts.
- Every email sent to everyone, on the same schedule, since launch.
- A win-back campaign to users who churned before the product worked.
