# Attribution and Incrementality

## What attribution does and does not do

Attribution distributes credit for an observed conversion among touchpoints. It answers "which
touchpoints were present", not "which touchpoint caused this".

| Question | Tool |
|---|---|
| Which channel gets credit? | An attribution model |
| Where does the journey leak? | Funnel and path analysis |
| Would this conversion have happened anyway? | Holdout, geo test, or experiment |
| What is the marginal return of more spend? | Spend-step test |

## Models and their biases

| Model | Credits | Over-credits | Use for |
|---|---|---|---|
| Last click | Final touchpoint | Brand search, retargeting, direct | Channel-level budget defence |
| First click | First touchpoint | Awareness channels | Top-of-funnel investment cases |
| Linear | All touchpoints equally | Long, noisy journeys | Journey overview |
| Position-based (40/20/40) | First and last | Both ends | Balanced default |
| Time decay | Recent touchpoints | Closing channels | Short consideration cycles |
| Data-driven | Modelled contribution | Whatever the model learned from | Platforms with enough volume |

Every model is a choice about who gets paid. Say which one produced the number, in the report, next to
the number.

## Why platforms disagree

| Cause | Effect |
|---|---|
| Different windows (7-day click vs 28-day) | Platform A credits more conversions |
| Different identity graphs | Platform counts cross-device, analytics does not |
| View-through conversions | Platform credits impressions that never clicked |
| Modelled conversions | Platform estimates where it cannot observe |
| Duplicate events | Both platforms claim the same conversion |

A 20–40% gap between platform and analytics is normal. A gap above 50%, or a platform reporting more
conversions than the site recorded, is a tracking defect.

## Incrementality

Causation requires a counterfactual. Three designs, in increasing cost:

| Design | How | Strength | Cost |
|---|---|---|---|
| Holdout | Suppress a random share of the audience | Strong, clean | Forgoes revenue on the holdout |
| Geo test | Run in matched regions, compare with control regions | Strong, if regions are matched | Complex, slow, confounded by regional events |
| Spend step | Change spend in steps, observe marginal response | Directional | Noisy, affected by seasonality |
| Pre/post | Compare before and after | Weak | Cheap, and usually wrong |

### Holdout design

```markdown
Population:   all eligible users in the campaign audience
Split:        random, 90% exposed / 10% held out
Duration:     long enough for the full conversion lag (state it)
Primary:      conversions per eligible user, exposed vs held out
Decision:     lift = (rate_exposed − rate_heldout) ÷ rate_heldout
Guardrail:    no increase in complaints or support volume
Limits:       holdout users may still be reached by other channels
```

Report the lift with a confidence interval. A 6% lift with a ±8% interval is not evidence of anything.

### Geo test cautions

- Match regions on baseline volume, not population.
- Check for confounders: a competitor's launch, a holiday, a price change.
- Run long enough to cover a full purchase cycle.
- Pre-register the analysis, or the result will be chosen after the fact.

## Reading attribution responsibly

| Situation | Reading |
|---|---|
| Brand search has the best ROAS | It captures demand created elsewhere; not incremental by default |
| Retargeting looks efficient | It reaches people already close to converting |
| Display shows no conversions | It may create demand measured by search later |
| Email drives most revenue | It often closes journeys that started in paid |
| Affiliate has the lowest CPA | Coupon and brand-bidding partners inflate credit |

None of these are arguments to cut the channel. They are arguments to measure incrementality before
deciding.

## Reporting the model

```markdown
Attribution: last click, 30-day click, 1-day view.
Known bias: over-credits brand search and retargeting; under-credits upper-funnel.
Incremental evidence: holdout on paid social, +14% conversions (95% CI 6–22%), Nov 2026.
```

Two lines turn a contested number into a usable one.
