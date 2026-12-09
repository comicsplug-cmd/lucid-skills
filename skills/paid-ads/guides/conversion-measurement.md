---
id: conversion-measurement
component: measurement
domain: paid-ads
summary: Count each conversion once, state the attribution window, and measure incrementality where the budget justifies it.
load_when: Platform-reported conversions do not match revenue — "Google says 400 and Shopify says 260".
bends_when: two platforms claim the same order — the sum exceeds the business's total, and the deduplicated number lives in your warehouse
sources: [google-ads, meta-auction, motion]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A conversion is a definition, not a number.** "Purchase" meaning three different things produces three reports and one argument, so the count is unusable before it is compared. → Define the event once and use it everywhere.

**Two trackers seeing one order produce two orders.** Browser and server each report the purchase without a shared key, so every channel looks better than it is. → Deduplicate with a shared event id.

**A window shorter than the sales cycle erases the creator.** A seven-day click window on a sixty-day cycle credits the last touch and removes the channel that made the demand. → Match the window to the cycle.

**The platform number is a direction, not a total.** Two platforms claiming the same order is arithmetic, so their sum cannot be the business's revenue. → Reconcile against the warehouse and record the gap.

## What good looks like

A conversion is defined once, deduplicated between browser and server, and attributed with a window that is written down. The largest channel has an incrementality measurement, not just a platform-reported number.

## How to

1. Define the event precisely — order placed, order shipped, subscription started — and use one definition across every platform. "Purchase" meaning three different things produces three different numbers and one argument.
2. Deduplicate browser and server events with a shared event id. Without it, the same order is counted twice and every channel looks better than it is.
3. Match the attribution window to the sales cycle. A seven-day click window on a sixty-day B2B cycle credits the last touch and erases the channel that created the demand.
4. Expect platforms to disagree, and reconcile against the warehouse rather than against each other. Two platforms both claiming the same order is arithmetic, not fraud.
5. Measure incrementality with a geo holdout or a spend-level test on your largest channel. The number that decides budget is the lift over not spending.
6. Split branded from non-branded. Brand campaigns harvest demand created elsewhere and report a return that belongs to another channel.
7. Reconcile monthly with finance and record the gap. A stable 20% gap is a measurement bug with a known cause, and worth fixing.

## Worked example

```
platform   reported   warehouse   gap     cause
google     412        268         +54%    view-through + brand
meta       305        212         +44%    modelled conversions
```

The gap is the finding; the platform number is a direction, not a result.

## Variations

- **Modelled conversions** fill gaps where consent or tracking limits observation; they are estimates and should be labelled as such in reporting.
- **Marketing mix modelling** suits large budgets across many channels; it needs two years of data and answers a different question from a holdout.
- **Post-purchase surveys** catch what no pixel sees, at the cost of self-report bias.
- **Server-side tracking** improves match rates and moves the consent question to your own infrastructure.

## Where this bends

Assumes each platform counts its own conversions. Two platforms claim the same order, the sum exceeds the
business's total, and the reconciling number lives in your warehouse rather than in either report. `motion`

## Signals you got it wrong

- Summing platform-reported conversions and calling it revenue.
- Two purchase events firing per order, from pixel and server, with no deduplication.
- A seven-day window used for a product with a ninety-day consideration period.
- Brand and non-brand in one campaign, with one reported ROAS.
- No holdout ever run, and a budget defended by a dashboard the platform produced.
