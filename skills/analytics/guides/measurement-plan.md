---
id: measurement-plan
component: measurement-plan
domain: analytics
summary: Write the questions first, then the metrics, then the events — in that order.
load_when: Starting measurement for a product or campaign, or a dashboard exists with no decisions — "I don't know what to measure".
bends_when: the question arrives after the metric was fixed — the plan then documents a decision nobody made
sources: [ga4, kaushik-measurement]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**A metric derived from no decision measures nothing that will be used.** An event added without a question becomes a dashboard nobody opens, and its maintenance outlives the curiosity that prompted it. → Start each row with the decision it would change and drop rows with none.

**A metric's four parts are the definition.** Numerator, denominator, window and exclusions each produce a different number, so a name alone leaves four meetings free to disagree. → Write the four in words before any code or event exists.

**A target agreed after launch cannot tell you whether you succeeded.** A target chosen once the result is visible is fitted to the result and carries no information. → Agree targets before launch and record the baseline and the date it was measured.

**Every collected field is a liability with a retention cost.** Personal data in an event property stays in logs and exports after the question that justified it is answered. → Write exclusions into the plan alongside inclusions and treat consent state as part of the metric.

**Measurement rots when the product changes.** A plan with no owner becomes a description of the product at the date it was written. → Assign an owner and a review date, and connect leading behaviour to closed outcomes on long cycles.

## What good looks like

A short document mapping each business question to a metric, each metric to the events that produce it,
and each event to an owner. A new event must name the question it would answer or it is not added.

## How to

1. **List the decision questions.** "Did the launch increase qualified trials?" not "track engagement".
   A metric with no decision behind it becomes a dashboard nobody opens.
2. **Derive the metrics, not the other way round.** For each question, the smallest set of numbers that
   would settle it. Include the baseline and the date it was measured.
3. **Define each metric in words before code.** Numerator, denominator, window, exclusions. "Active user"
   without those four is four different numbers in four meetings.
4. **Map to events and properties.** One event per meaningful action, with the properties needed to
   segment it. If a property is not used in any question, it is a liability under privacy law.
5. **Assign an owner and a review date.** Measurement rots when the product changes and nobody owns the
   fix. The review date is what makes that visible.
6. **Decide what will not be measured.** Consent and data minimisation are reasons to collect less, not
   more. Write the exclusions down.
7. **Write the five-step contract.** Kaushik's model makes measurement a business contract:
   objectives, goals, KPIs, targets, segments — covering acquisition, behaviour and outcomes. Targets
   must be agreed before launch or success is undecidable.

## Worked example

```
Question    Did the repeat-order launch cut Monday effort?
Metric      median minutes from order start to submit
            baseline 90min (week 2026-11-02); target 30min
Events      order_started, order_submitted
Properties  source=repeat|manual, account_id, duration_ms
Owner       finance-product; review 2027-01-31
Not measured  keystrokes, mouse paths, card number fields
```

The last line matters: the temptation to instrument everything grows with the tool, not with the need.

## Variations

- **GA4** — event-centric, so a plan written for pageviews has to be translated. Universal Analytics
  stopped processing on 2023-07-01 and access ended from 2024-07-01, so a plan that still names UA is
  describing a system that no longer exists.
- **B2B long cycles** — the decision may be a quarter away. Instrument the leading behaviour and
  connect it to the closed outcome later with an agreed key.
- **Privacy** — consent state is part of the plan, not an implementation detail. Decide what the metric
  means when a share of users decline.
- **Small teams** — five questions, five metrics. A forty-metric plan is a wishlist.

## Where this bends

Assumes the question comes first. When it arrives after the metric is fixed, the plan documents a decision nobody made. `kaushik-measurement`

## Signals you got it wrong

- A list of events with no questions behind them.
- A metric whose definition changes between meetings.
- No baseline for a target.
- Nobody can say who fixes it when the product changes.
