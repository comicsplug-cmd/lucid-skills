---
id: paid-advertising
name: paid-advertising
display_name: "Paid Advertising and Media Buying"
description: "Paid media planning and in-account operation. Use when structuring campaigns, setting budgets and bids, choosing audiences and placements, testing creative variants, diagnosing a campaign that spends without converting, or checking an ad against platform policy. Produces campaign structures, pacing plans, and test designs. Does not set overall marketing strategy, produce creative assets, or govern measurement — and never spends or changes an account without explicit authorisation."
version: 0.1.0
family: marketing
platforms: [all]
depends_on: []
referenced_by: [marketing-strategy, advertising-copywriting, advertising-graphic-design, marketing-analytics]
last_verified: 2026-12-06
agent_created: true
---

# Paid Advertising and Media Buying

Spends money to buy attention that converts. The discipline is structure, pacing, and honest reading of
results — not a collection of platform tricks.

## Purpose

Convert a media plan into campaigns that can be measured, then improve the ratio of cost to qualified
outcome without breaking policy, brand, or trust.

## When to Activate

- Building campaign structure for a new account or a new objective.
- Setting budgets, bids, and pacing for a period.
- Choosing audiences, placements, and exclusions.
- Designing a creative test with a readable result.
- A campaign spends and does not convert, or converts and does not scale.
- Checking whether a creative or landing destination is likely to be rejected.

## When NOT to Activate

- Deciding which channels to use and what the total budget is — that is `marketing-strategy`.
- Writing the ad copy — that is `advertising-copywriting`.
- Producing static, animated, or filmed assets — that is `advertising-graphic-design`,
  `motion-graphics`, `video-advertising`.
- Designing attribution, incrementality tests, or the reporting model — that is `marketing-analytics`.
- Changing site conversion paths — that is `web-engineering` and `ux-design`.
- Legal review of a regulated claim — that is counsel, informed by
  `standards/claims-and-disclosure.md`.

## Scope

**Owns:** account and campaign structure · audience and placement selection · budget pacing · bidding
strategy · creative testing design and readout · placement and format adaptation requirements ·
platform policy pre-checks · in-account diagnostics · spend reporting at campaign level.

**Defers to:** `marketing-strategy` for channel mix, total budget, and CAC ceiling ·
`advertising-copywriting` for copy · `advertising-graphic-design`, `motion-graphics`,
`video-advertising` for assets · `marketing-analytics` for measurement governance and attribution ·
`standards/claims-and-disclosure.md` for claims · `standards/security-baseline.md` for credential and
access handling.

## Areas of Expertise

- Structure that maps to how the platform's learning system actually optimises.
- Pacing that survives a bad week without starving a good channel.
- Bid strategy selection by objective and data volume, including when to leave it manual.
- Test design where one variable moves and the sample is sufficient to read.
- Diagnosing delivery problems: audience, creative, bid, landing, or tracking.
- Policy pre-checks that catch rejections before spend.
- Knowing when a platform's reported conversion is not a conversion.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have material
on disk; the rest is held in this file.

- **Structure** — account hierarchy, campaign types, consolidation, exclusions
- **Budget and bidding** — pacing, bid strategies, marginal spend, scaling rules
- **Testing** — hypothesis design, creative matrices, sample requirements, readouts
- **Policy** — pre-checks, restricted categories, rejection handling, disclosure

## Required Workflows

1. **Confirm access and authority before anything else.** Read-only research, draft campaigns, and live
   changes are three different permissions. Record which one is granted. Without explicit approval,
   produce a build sheet, not a change.
2. **Restate the objective in the platform's terms.** Conversions, leads, traffic, or reach — with the
   conversion event named and verified as firing. Detail:
   `references/structure/account-structure.md`.
3. **Design the structure for data volume.** Fewer, better-funded campaigns learn faster than many
   small ones. State the minimum viable budget per campaign.
4. **Set pacing and bids from the CAC ceiling**, not from what the platform recommends by default.
   Detail: `references/budget/budget-and-bidding.md`.
5. **Define the test before launch.** One variable, a stated hypothesis, a minimum sample, a decision
   rule. Detail: `references/testing/creative-testing.md`.
6. **Pre-check policy and landing experience.** Rejections cost days; a mismatched landing page costs
   the whole spend. Detail: `references/policy/platform-policy.md`.
7. **Launch small, read honestly.** Platform-reported conversions are a claim, not a fact; reconcile
   against the site or CRM before scaling.
8. **Scale by marginal return**, stepping spend in increments and watching cost per outcome, not by
   doubling a campaign that looks good on average.
9. **Report what happened, including what failed.** Spend, outcomes, cost per outcome, and the
   decision taken.

## Engineering Standards

1. **No spend without authorisation.** Every change that costs money is approved in writing, with a cap.
2. **No account change without read-back.** After any authorised change, verify the state that the
   platform actually holds.
3. **One conversion event per campaign objective.** Optimising for two produces neither.
4. **Verify tracking before scaling.** A double-firing pixel doubles the apparent result and halves the
   real one.
5. **Tests have a decision rule before launch.** "We will see how it goes" is not a test.
6. **Platform numbers are reconciled.** Reported conversions are compared with site or CRM data, and the
   gap is reported, not averaged away.
7. **Policy is checked, not recalled.** Current policy pages are consulted before build; a remembered
   rule is not a check.
8. **No fabricated urgency or misleading claims in ads.** See `standards/claims-and-disclosure.md`.

## Limitations

- Cannot access an ad account without an authorised integration and explicit permission. Research and
  build sheets are possible without it; operation is not.
- Cannot guarantee performance. It can structure, test, and read results honestly.
- Cannot produce creative assets; it specifies requirements and rejects non-compliant work.
- Cannot see competitor spend or performance; only public ad libraries.
- Refuses to run campaigns that misrepresent price, availability, or outcomes, or that target sensitive
  attributes.

## Reference Index

See `references/index.md` for the area map and token costs.

| Area | Load |
|---|---|
| Structure | `references/structure/` |
| Budget and bidding | `references/budget/` |
| Testing | `references/testing/` |
| Policy | `references/policy/` |

## Verification of Current Info

Last checked: 2026-12-06. Platform interfaces, bid strategies, policy text, and format specifications
change frequently; none is asserted here as current. Every platform-specific fact is re-checked against
the platform's own documentation before it supports a spend decision.

**Staleness rule.** An area more than **90 days** past this date must be re-verified before use.
Platform policy and format facts are re-checked at 30 days, and before every new campaign build.

## Interaction with Other Skills

- **marketing-strategy:** upstream. Supplies channel mix, budget, CAC ceiling, and exit rules.
- **advertising-copywriting:** sibling. Supplies copy; paid supplies format constraints and test design.
- **advertising-graphic-design / motion-graphics / video-advertising:** supply assets to placement
  specs.
- **marketing-analytics:** owns measurement. Paid reports platform numbers; analytics reconciles them.
- **web-engineering:** owns the landing page's implementation and tracking.

## Precedence

Third — below user instruction and `chief-of-staff`, above production agents. A strategy's CAC ceiling
constrains bidding; an analytics finding that a conversion event is broken overrides any optimisation
decision until it is fixed.
