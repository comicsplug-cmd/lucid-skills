# Budget and Bidding

## Pacing

| Pattern | Use when | Risk |
|---|---|---|
| Even daily | Stable demand, always-on | Underspends on high-intent days |
| Front-loaded | Launch, time-bound offer | Exhausts audience early |
| Dayparted | Demand concentrates by hour | Loses overnight conversions |
| Accelerated | Learning phase, urgent test | Spends the cap before noon |

Pace against plan-to-date, not against the total. "60% of budget spent" in week one of a quarter is a
warning, not an achievement.

## Budget guards

Every campaign gets three numbers before launch:

1. **Daily cap** — the maximum a bad day can cost.
2. **Monthly cap** — the maximum a bad month can cost.
3. **Stop rule** — cost per outcome above X for Y consecutive days.

Without the third, the first two only limit the size of the loss.

## Bid strategies

| Strategy | Needs | Fails when |
|---|---|---|
| Manual CPC / cost cap | Operator attention, clear economics | Nobody adjusts it |
| Maximise clicks | Traffic objective, top-of-funnel | Optimises clicks that never convert |
| Maximise conversions | ~50 events/week | Volume too low: erratic delivery |
| Target CPA | 30+ conversions in the window, stable economics | Target set below achievable: near-zero delivery |
| Target ROAS | Reliable revenue value per conversion | Revenue attribution is wrong |
| Impression share / reach | Brand or awareness objective | Judged on conversion metrics |

Do not set a target CPA below the observed achievable CPA and expect the platform to find a way. It
responds by not spending.

## Marginal scaling

Average CPA hides the decision. Scale in steps and read the marginal cost.

```
Step 1: €100/day → CPA €38
Step 2: €130/day → CPA €40   (marginal CPA €48)  → continue
Step 3: €170/day → CPA €47   (marginal CPA €78)  → stop, return to €130
```

The marginal CPA is what the next euro costs. When marginal CPA exceeds the CAC ceiling, the channel is
at its efficient size, regardless of how good the average looks.

## Reallocation

| Situation | Move |
|---|---|
| Channel at marginal ceiling | Hold; move incremental budget to the next best marginal return |
| Channel below ceiling with headroom | Increase in 20–30% steps, one per week |
| New channel test | Fixed cap, fixed end date, decision rule |
| Creative fatigue (CTR falling, frequency rising) | Refresh creative before budget |
| Seasonal CPM spike | Reduce spend or shift to cheaper placements; do not chase |

## Budget arithmetic

```
Daily budget × days in period = planned spend
Planned spend ÷ expected cost per outcome = expected outcomes
Expected outcomes × value per outcome = expected return
```

Show it. A budget without expected outcomes is a donation.

## Common failures

| Failure | Cause | Correction |
|---|---|---|
| Spend full, zero conversions | Tracking broken, or destination mismatch | Verify event firing before changing bids |
| CPA doubles after budget increase | Audience saturation | Expand audience, refresh creative |
| Great week, terrible next | Learning phase reset by edits | Stop editing live campaigns daily |
| Cheap conversions that never activate | Optimising for a shallow event | Move the optimisation event deeper |
| Platform reports 2× site conversions | Duplicate event firing | Fix tracking; report the discrepancy |

## Authorisation

Any change that increases spend, changes a bid strategy, or launches a campaign requires:

- a written request with the cap;
- the approver's name and date;
- a read-back of the resulting account state after the change.

A budget change nobody approved is not a media decision; it is an incident.
