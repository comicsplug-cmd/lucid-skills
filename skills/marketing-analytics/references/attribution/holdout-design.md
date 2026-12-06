# Holdout Design

## Why a holdout

Attribution tells you which touchpoints were present. A holdout tells you whether the spend changed
anything. They answer different questions, and only one of them is causal.

## Design

```markdown
Population:  all eligible users in the campaign audience
Split:       random, 90% exposed / 10% held out
Duration:    long enough for the full conversion lag (state it: 30 days here)
Primary:     conversions per eligible user, exposed vs held out
Analysis:    lift = (rate_exposed − rate_heldout) ÷ rate_heldout
Guardrail:   no increase in support volume or complaints
Owner:       [name]
Pre-registered: yes (metric, window, and threshold fixed before launch)
```

## Sample size, roughly

| Baseline rate | Detectable lift | Users per arm |
|---|---|---|
| 2% | +20% relative | ~40,000 |
| 2% | +10% relative | ~160,000 |
| 10% | +10% relative | ~30,000 |
| 10% | +5% relative | ~120,000 |

If the audience cannot support the sample, the honest output is "this test cannot answer that question
at this traffic", not a smaller test with a confident conclusion.

## Leakage

| Leak | Effect | Mitigation |
|---|---|---|
| Holdout sees the same ads via another channel | Understates lift | Hold out across channels, not one |
| Holdout converts through organic brand search | Overstates lift if not measured | Measure total conversions, not channel-attributed |
| Retargeting reaches the holdout | Contaminates control | Exclude the holdout from all paid audiences |
| Long conversion lag | Cuts off late conversions | Match the window to the lag |

## Geo tests

Use when user-level splitting is impossible (e.g. brand campaigns, TV, OOH).

| Step | Do |
|---|---|
| 1 | Match regions on baseline volume, not population |
| 2 | Randomise which regions are treated |
| 3 | Check for confounders: competitor launches, holidays, price changes |
| 4 | Run for a full purchase cycle |
| 5 | Pre-register the analysis |

Matched-market methods (synthetic control) are more credible than a simple pre/post comparison, which is
usually just seasonality.

## Reading the result

| Result | Read | Action |
|---|---|---|
| Lift positive, interval excludes zero | Incremental | Scale, and re-test at higher spend |
| Lift near zero, interval tight | Not incremental | Cut or restructure |
| Lift positive, interval wide | Inconclusive | Extend, or accept the uncertainty and say so |
| Lift negative | Cannibalisation or a broken test | Investigate before concluding |

## Reporting

```markdown
Paid social holdout, Nov 2026: 92,000 eligible, 9,200 held out.
Conversions per 1,000: 41.2 exposed · 36.1 held out → +14% lift (95% CI +6% to +22%).
Interpretation: roughly 14% of these conversions would not have happened without the spend.
Caveat: holdout could still be reached by organic and email; measured on total conversions.
```

Two lines of caveat turn a contested number into a usable one.

## Cost

A holdout forgoes revenue on the control group. At 10% for four weeks, that is 10% of four weeks' revenue
— usually far cheaper than a year of spending on a channel that was never incremental.
