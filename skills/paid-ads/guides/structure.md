---
id: structure
component: structure
domain: paid-ads
summary: Objective first, then campaign, then ad set, then ad — each level changing one thing.
load_when: Setting up an account, or an account has accumulated campaigns nobody can explain — "my ad account is a mess".
bends_when: the campaign type is automated and collapses the levels — structure then means the asset groups and signals, not the tree
sources: [google-ads, meta-ads, godtier-ads, solutions8]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**The objective is the root of the tree.** Every level below it optimises toward that outcome, so a traffic objective paired with a revenue goal is an error no creative can correct. → Choose the objective before building anything.

**One variable per ad set is what makes a result interpretable.** If audience, bid and creative all change together, a win cannot be attributed to any of them. → Change one thing per level.

**Parallel campaigns for the same audience compete with themselves.** They bid up each other's auctions and split the conversion signal the optimiser needs. → Turn off the old before turning on the new.

**An account accretes experiments by default.** Old campaigns with no spend still hold structure and confuse the next reader, so the tree decays without maintenance. → Audit on a schedule and archive what has stopped learning.

## What good looks like

Every campaign has one objective and one budget decision it answers, every ad set changes exactly one
targeting or bidding variable, and an outsider can say what each level is testing in a sentence.

## How to

1. **Choose the objective before the channel.** Both platforms structure the account around the outcome:
   Meta lists sales, leads, engagement, traffic, awareness and app promotion. Optimising for traffic and
   wanting sales is a structural error that no amount of creative can fix.
2. **One job per campaign.** Split by objective, geography with different economics, or budget strategy —
   not by product category unless the economics differ.
3. **One variable per ad set.** If the audience and the bid strategy and the creative all change, a win
   teaches you nothing.
4. **Turn off the old before turning on the new.** Parallel campaigns for the same audience bid against
   each other and split the conversion signal.
5. **Name for the hypothesis.** `2026-Q1 | Sales | US | broad-create-v2` is a name that explains the
   test. `Campaign 7` is a name that explains nothing in six weeks.
6. **Audit the account on a schedule.** Accounts accrete experiments. An annual pass that archives
   everything with no spend or no learning is worth more than a new feature.
7. **Keep an SOP, not a bag of hacks.** God Tier Ads argues that frameworks survive UI and hack churn,
   and reports 200+ documented updates to its playbook since 2020. Use practitioner SOPs for
   repeatability, then verify concrete settings against current platform help.

## Worked example

```
Objective    sales
Campaign     US | sales | tROAS 2.5
  Ad set A   broad audience, Advantage+ placements
  Ad set B   customer list, same placements
  Ads        three creatives, identical in both sets

What is tested: audience only. Creative is held constant so the
audience result is clean. Three creatives run in both sets, so the
creative result is also clean across a fair comparison.
```

The structure encodes the experiment. A report can answer both questions without decomposition.

## Variations

- **Small budgets** — one campaign, one ad set, several creatives. Splitting a small budget into four
  cells starves all of them of signal.
- **Multi-market** — split only where price, currency, or delivery cost differ. A country split with
  identical economics wastes the learning.
- **Brand vs non-brand search** — separate them. Brand absorbs demand the campaign did not create and
  flatters the numbers.
- **Full-funnel accounts** — keep prospecting and retargeting in separate campaigns with separate
  measurement; the retargeting conversion was often already won.

## Where this bends

Assumes the account tree is the lever. In Performance Max the levels collapse, and structure becomes asset groups and signals. `google-ads`

## Signals you got it wrong

- Two campaigns compete for the same audience and the same creative.
- Nobody can say what an ad set is testing.
- The objective is traffic and the report celebrates revenue.
- Spend is spread evenly across campaigns regardless of return.
