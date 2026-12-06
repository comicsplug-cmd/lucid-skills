# Budget and Funnel Arithmetic

## The chain

Work backwards from the objective. Every step divides by a rate, and every rate carries its source.

```
Required customers        = objective
Required qualified leads  = customers ÷ close rate
Required leads            = qualified ÷ qualification rate
Required sessions         = leads ÷ session-to-lead rate
Required clicks           = sessions ÷ click-to-session rate
Required impressions      = clicks ÷ CTR
Required spend            = clicks × CPC
```

Show the table, not just the answer. A total with hidden rates cannot be argued with, and therefore
cannot be corrected.

| Step | Value | Rate | Source |
|---|---|---|---|
| Customers | 180 / mo | — | Objective |
| Qualified leads | 1,500 | 12% close | CRM, trailing 6 mo |
| Leads | 3,000 | 50% qualify | Sales definition, 90 days |
| Sessions | 60,000 | 5% lead rate | Analytics, 90 days |
| Clicks | 75,000 | 80% session rate | Analytics |
| Impressions | 1,875,000 | 4% CTR | Platform, 90 days |
| Spend | €60,000 | €0.80 CPC | Platform, 90 days |

If the resulting spend exceeds the budget, the plan has three honest levers: raise a rate (hard), lower
the objective (a business decision), or change the mix (a strategy decision). Inventing a better CTR is
not one of them.

## CAC ceiling

The ceiling is derived from unit economics, not from what competitors appear to spend.

```
Maximum CAC = LTV × (1 − target margin) × payback tolerance
```

Worked example: subscription at €40/month, 30-month average life, 70% gross margin, 12-month payback
tolerance.

- LTV (gross margin) = €40 × 30 × 0.70 = €840
- 12-month payback tolerance caps CAC at first-year gross profit: €40 × 12 × 0.70 = €336
- Ceiling = **€336 per customer**, not €840.

State which ceiling is in force and why. A CAC ceiling above the payback tolerance is a financing
decision, and it belongs to the business, not to marketing.

Blended CAC hides channel reality: report per channel, and separately for new versus returning demand.

## Allocation: proven, experimental, reserve

A defensible split for an established programme:

| Bucket | Share | Purpose | Rule |
|---|---|---|---|
| Proven | 60–70% | Channels with 90+ days of stable CAC under ceiling | Protect, do not "optimise" weekly |
| Experimental | 15–25% | New channels, audiences, formats | Each test has a hypothesis, a budget cap, and a stop date |
| Reserve | 10–15% | Seasonality, opportunity, overrun | Unspent is acceptable; unallocated is not |
| Production | Included, not hidden | Creative, tools, fees | Subtract from the total first |

Early-stage or pre-launch programmes invert this: experimental dominates, because there is no proven
channel yet. Saying "we have no proven channel" is a plan, and a better one than pretending.

## Marginal, not average

Budget decisions are marginal. The next €1,000 goes where its expected return is highest, not where
the historical average is highest.

Practical consequence: a channel with 5× ROAS at €5k/month may return 1.2× on the next €5k. Ask for
the curve, or build it by stepping spend in 20% increments and observing CAC, not by doubling and
reading the average.

## Seasonality and pacing

- Pace to the calendar, not to the month: retail, B2B fiscal cycles, and holiday CPM inflation are
  predictable and should be in the plan.
- Keep 10% unspent until the last week of the quarter. Underspending a good channel is cheaper than
  overpaying for a bad one.
- Report spend-to-date against plan-to-date, not against total budget. "We have spent 60% of budget"
  means nothing in month one.

## What the budget must include

Costs that are routinely omitted, and then overrun by exactly their amount:

- creative production and iteration (usually 10–20% of media for performance, more for brand);
- landing page and tracking implementation;
- tooling: analytics, attribution, creative automation, monitoring;
- agency or contractor fees;
- taxes, currency, and platform fees where applicable;
- the cost of the person who will read the reports.

## Failure modes

| Symptom | Likely cause | Response |
|---|---|---|
| Spend on plan, conversions 40% below | A rate assumption is wrong | Close the assumption with data before adding budget |
| CAC rising while spend flat | Creative fatigue or audience saturation | Refresh creative before raising budget |
| Blended CAC fine, one channel terrible | Averaging hides it | Split reporting by channel and by new/returning |
| Every channel "needs more budget" | No marginal analysis | Request the response curve per channel |
