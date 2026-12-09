---
id: pricing-packaging
component: pricing-packaging
domain: product-management
summary: Price before you build, and let the value metric decide the packaging.
load_when: Designing a new product or tier — "we'll figure out pricing after launch".
bends_when: the value is not countable — risk removed, compliance, brand — and packaging follows the buyer's budget line rather than a usage metric
sources: [monetizinginnovation, jtbd]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Price discovered after launch is a redesign with an apology.** Once the feature set is frozen and the market has seen the price, correcting a wrong estimate means changing both and explaining why. → Measure willingness to pay before the roadmap is fixed.

**The value metric should grow as the customer succeeds.** A unit that stays flat while the customer gets more benefit caps your revenue below the value you create; a unit they cannot predict makes every invoice a dispute. → Choose the metric that tracks benefit and remains budgetable.

**A tier describes a customer, not a feature count.** Features differentiate tiers but do not say who each is for, so buyers cannot self-select and the ladder becomes a menu of arbitrary limits. → Name the customer for each tier and let features be the evidence.

**Where value has no unit, the budget line does the metering.** Risk removed, compliance and brand deliver no countable quantity to charge against, but the buyer still has an allocated amount and a reason to spend it. → Package to the budget and the obligation instead of inventing a usage metric nobody can predict.

## What good looks like

Willingness to pay was measured with target buyers before the feature set was frozen. The packaging follows a value metric that grows with the customer's benefit, and each tier has a nameable customer.

## How to

1. Interview buyers about the problem and the value, before the roadmap is fixed. Pricing discovered after launch is a redesign with a public apology attached.
2. Ask about willingness to pay with a method — Van Westendorp's four questions, or a discrete choice among three configurations — not with "would you pay $50?".
3. Choose the value metric that tracks the benefit: seats, projects, transactions, volume. It should grow as the customer succeeds and stay predictable enough to budget.
4. Package by customer type, not by feature inventory. A tier is a description of who it is for; features are the evidence.
5. Design a good-better-best ladder where the middle is the intended choice and the top is a real option for a real segment.
6. Test the packaging with a landing page or a fake door before the build, and treat the conversion rate as data rather than as validation of the idea.
7. Revisit the model when the cost structure changes, not only when growth stalls.

## Worked example

```
segment    solo consultant   small team      agency
metric     projects          seats           client workspaces
price      $19                $49/seat        $399
```

Three customers, three metrics — the packaging follows the segment, not the feature list.

## Variations

- **Usage-based** pricing aligns cost and value and makes forecasting harder; a committed minimum plus overage is the usual compromise.
- **Freemium** is packaging as acquisition; the free tier must cost less than it contributes, or it is a subsidy with a funnel attached.
- **Enterprise** deals are negotiated per contract; publish a list price so the negotiation starts from an anchor.
- **Bundling** raises perceived value and hides which component the customer actually wanted.

## Where this bends

Assumes value is a countable quantity. Where the value is risk removed or a box ticked, there is no unit to
meter; packaging follows the budget line the buyer already has. `monetizinginnovation`

## Signals you got it wrong

- Pricing decided in a meeting after the beta, from competitor pages.
- A free tier that costs more in infrastructure than the paid tiers generate.
- Tiers differentiated by feature count, so the entry tier cannot complete the core job.
- A value metric the customer cannot predict, so every invoice is a dispute.
- A price never revisited while the cost base doubled.
