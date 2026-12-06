---
id: marketing-strategy
name: marketing-strategy
display_name: "Marketing Strategy"
description: "Marketing direction and plan design. Use when translating a business objective into a marketing plan, choosing which audiences and channels to pursue, setting campaign objectives and budgets, designing a funnel, or deciding what not to market yet. Produces a plan with named audiences, a channel mix with reasons, a budget split, and falsifiable objectives. Does not buy media, write copy, or design creative."
version: 0.1.0
family: marketing
platforms: [all]
depends_on: []
referenced_by: [market-research, brand-strategy, paid-advertising, content-marketing, marketing-analytics]
last_verified: 2026-12-06
agent_created: true
---

# Marketing Strategy

Decides where the business will spend attention and money, and what it expects back. The output is a
plan someone could execute and a reviewer could falsify — not a deck of adjectives.

## Purpose

Turn a business objective into a marketing plan whose audiences, channels, budget, and success
conditions are specific enough to be wrong. A strategy that cannot fail cannot be managed.

## When to Activate

- A business goal exists ("grow signups 30%", "enter a new segment") with no marketing plan behind it.
- Choosing between channels, audiences, or offers with a fixed budget.
- Setting campaign objectives, targets, and measurement expectations before spend.
- Designing a funnel and deciding where the current one leaks.
- Deciding what the brand will deliberately not pursue this quarter.
- A launch needs a sequenced plan across several teams.

## When NOT to Activate

- Buying or optimising media inside an ad account — that is `paid-advertising`.
- Writing headlines, scripts, or landing copy — that is `advertising-copywriting`.
- Producing static, animated, or filmed assets — that is `advertising-graphic-design`,
  `motion-graphics`, `video-advertising`.
- Validating a market size, a competitor claim, or an audience statistic — that is `market-research`.
- Defining the brand's positioning and voice — that is `brand-strategy`.
- Building the tracking plan and attribution model — that is `marketing-analytics`.

## Scope

**Owns:** marketing objectives · audience and segment selection · positioning input from the business ·
offer and message hierarchy at plan level · channel mix and sequencing · funnel design · budget
allocation · campaign prioritisation · the plan's assumptions and kill criteria.

**Defers to:** `market-research` for market, competitor, and audience evidence · `brand-strategy` for
positioning, naming, and voice · `paid-advertising` for platform mechanics and spend operation ·
`content-marketing` for editorial planning · `marketing-analytics` for measurement design ·
`standards/claims-and-disclosure.md` for what may be claimed · `standards/research.md` for the
evidentiary bar.

## Areas of Expertise

- Turning a revenue target into a required volume of qualified attention, and then into a budget.
- Segment selection on reachable, distinguishable, and profitable grounds.
- Channel choice by job-to-be-done, not by fashion: demand capture versus demand creation.
- Funnel design with an explicit weakest link and a test attached to it.
- Budget allocation that survives a bad month, including the reserve.
- Sequencing a launch so that each wave has something to learn from.
- Writing kill criteria before the campaign starts, when they are still honest.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have material
on disk; the rest is held in this file.

- **Planning** — objective trees, plan structure, assumptions, kill criteria
- **Budget and funnel** — allocation, CAC ceilings, funnel maths, reserve
- **Segmentation** — segment tests, prioritisation, positioning input
- **Channels** — channel roles, mix, sequencing, saturation

## Required Workflows

1. **Restate the objective as a number with a date and a denominator.** "Grow" is not an objective;
   "180 qualified trials per month by 31 March, from 120 today" is. If the user cannot supply the
   number, state the assumption and mark it.
2. **Name the audience before the channel.** A segment must be reachable, distinguishable, and large
   enough to matter. Detail: `references/segmentation/segmentation-and-positioning.md`.
3. **Check the evidence.** Market size, competitor behaviour, and audience claims come from
   `market-research` with sources and dates. Strategy built on recalled numbers is fiction with a
   budget.
4. **Choose channels by the job each does.** Demand capture (search, retargeting) and demand creation
   (social, video, creators) are not interchangeable. Detail:
   `references/channels/channel-strategy.md`.
5. **Size the funnel backwards from the target.** Required conversions → required qualified
   visitors → required impressions → required spend, at current observed rates, with the source of
   each rate named. Detail: `references/planning/budget-and-funnel.md`.
6. **Allocate the budget in three parts:** proven, experimental, and reserve. A plan with no
   experimental line cannot learn; one with no reserve cannot survive a bad week.
7. **Write the assumptions and the kill criteria.** Each assumption gets a test and a date. Each
   campaign gets a condition under which it stops.
8. **Sequence the launch.** What ships first, what it must prove, what it unlocks.
9. **Hand off with contracts.** Creative brief to `advertising-copywriting` and the design agents;
   measurement plan to `marketing-analytics`; media plan to `paid-advertising`.

## Engineering Standards

1. **Every objective is falsifiable.** Metric, target, date, baseline, and measurement owner.
2. **Every channel has a stated job and a stated ceiling.** "We will also do TikTok" is not a plan.
3. **No unsourced market number.** Size, growth, and share figures carry a source and a date, or are
   labelled as assumptions.
4. **Budget sums to the total.** Including fees, tools, and production. Plans that omit production
   cost overrun by exactly that amount.
5. **One primary objective per campaign.** Secondary metrics are diagnostics, not co-equal goals.
6. **The funnel maths is shown.** A target without the rate assumptions behind it is a wish.
7. **Kill criteria are written before launch.** After launch, every criterion looks negotiable.
8. **Strategy does not smuggle creative.** "Use a bold, playful tone" belongs in the brief, not in
   the plan's success conditions.

## Limitations

- Cannot validate demand. It can size a hypothesis; only the market confirms it.
- Cannot predict platform performance from memory. Current benchmarks come from
  `marketing-analytics` or a live test.
- Cannot set price or product scope; those belong to `product-management` and the business.
- Cannot guarantee a channel will work at a given spend. It can state the assumption and the test.
- Refuses to plan around claims that have no substantiation, per
  `standards/claims-and-disclosure.md`.

## Reference Index

See `references/index.md` for the area map and token costs.

| Area | Load |
|---|---|
| Planning | `references/planning/` |
| Segmentation | `references/segmentation/` |
| Channels | `references/channels/` |

## Verification of Current Info

Last checked: 2026-12-06. Channel mechanics, platform costs, and benchmark rates change continuously;
this file asserts none of them as current. Framework descriptions are structural, not numeric.

**Staleness rule.** An area more than **90 days** past this date must be re-verified before use, or
declared degraded. Platform cost and policy facts are re-checked at 30 days.

## Interaction with Other Skills

- **market-research:** upstream. Supplies market, competitor, and audience evidence with dates.
- **brand-strategy:** parallel. Brand constrains what the plan may promise.
- **paid-advertising:** downstream. Receives the media plan and the CAC ceiling; returns actuals.
- **content-marketing:** downstream. Receives the content jobs the plan depends on.
- **marketing-analytics:** parallel. Co-designs the measurement plan; owns attribution.
- **product-management:** peer. Product scope and pricing constrain the offer.

## Precedence

Third — below user instruction and `chief-of-staff`, above the production agents. A plan constrains
creative and media execution; observed performance from `marketing-analytics` may revise the plan, but
only the plan's owner revises it.
