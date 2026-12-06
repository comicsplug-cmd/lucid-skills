# The Marketing Plan

## Objective tree

A plan is a chain of arithmetic, not a list of activities. Build it top-down, then check it
bottom-up.

```
Business objective        revenue, margin, or retained accounts
  └─ Marketing objective  qualified demand created, in a period
      └─ Channel target    conversions per channel, per month
          └─ Input target  impressions, clicks, sessions, sends
              └─ Creative   the asset that produces the input
```

Each arrow is a rate. Every rate needs a source: measured, benchmarked, or assumed. An unlabelled
rate is the most common way a plan becomes fiction.

| Rate | Where it comes from | If unknown |
|---|---|---|
| Impression → click | Platform actuals, last 90 days | Assume, mark as assumption, test in wave 1 |
| Click → session | Analytics, last 90 days | Same |
| Session → lead | Site analytics or CRM | Same |
| Lead → qualified | Sales or CRM definition | Ask; do not invent a qualification rate |
| Qualified → paid | CRM closed-loop | The most commonly invented number in the plan |

## Plan skeleton

One page, in this order. If a section cannot be filled, that is the finding.

1. **Objective** — metric, baseline, target, date, owner.
2. **Audience** — two to four segments, each with size, reachability, and why now.
3. **Positioning input** — the promise the plan may make, sourced from `brand-strategy`.
4. **Offer** — what the audience is asked to do, and what they get.
5. **Channel mix** — per channel: job, format, budget, expected rate, owner.
6. **Funnel** — the arithmetic from spend to objective, with rates and sources.
7. **Sequence** — wave 1 / 2 / 3, and what each wave must prove before the next spends.
8. **Measurement** — primary metric, guardrails, review cadence, who reads it.
9. **Assumptions** — numbered, each with a test and a date.
10. **Kill criteria** — conditions under which a channel or campaign stops.
11. **Out of scope** — what this plan deliberately does not attempt.

## Assumption register

Assumptions are assets: they are cheap to test and expensive to be wrong about. Record them in a
table, never in prose, so they can be closed.

| # | Assumption | Confidence | Test | By when | Status |
|---|---|---|---|---|---|
| A1 | Search demand for "invoice reconciliation" is ≥ 2k/mo in-market | Low | Keyword tool + competitor ad presence | Week 1 | open |
| A2 | Trial → paid converts at ≥ 12% | Medium | Last 6 months of CRM | Week 1 | open |
| A3 | A 45-second demo video outperforms a static carousel | Low | Wave-1 split test | Week 3 | open |

An assumption closed as false is a plan revision, not a failure. A plan with no closed assumptions
after four weeks is not being measured.

## Kill criteria

Write them before launch. After launch, every threshold looks negotiable, and the person who owns the
budget is the worst judge of whether to stop.

Good kill criteria are:

- **Mechanical** — computed from data, not debated: "CPA > 2× ceiling for 14 consecutive days".
- **Time-boxed** — "at day 21, if qualified lead rate < 3%, stop".
- **Scoped** — they kill a channel or a creative line, not the whole strategy.
- **Paired with a lesson** — what will be concluded if the criterion triggers.

## Prioritisation

When capacity is short, order by expected contribution per unit of constraint, and name the
constraint. Three honest orderings:

| Constraint | Order by |
|---|---|
| Budget | Incremental return per currency unit, at the margin — not average ROAS |
| Team time | Hours to first learning, then expected value |
| Calendar | Dependency: what must exist before something else can be tested |

Average return hides the marginal decision. A channel at 4× ROAS can still be the wrong place for the
next euro if its next euro returns 0.6×.

## Plan review questions

Ask these of any plan, including your own:

1. If this plan fails, what will the failure look like, and on what date would we see it?
2. Which single number, if wrong by 50%, breaks the plan? Is it tested in wave 1?
3. Which line item has no owner?
4. What is being stopped to fund this?
5. Which claim in the creative has evidence behind it today?
