---
id: marketing-analytics
name: marketing-analytics
display_name: "Marketing Analytics and Attribution"
description: "Measurement of marketing activity. Use when writing a measurement plan, defining conversion events and UTM conventions, choosing or auditing an attribution model, diagnosing a tracking gap, or explaining why reported results disagree with the business's numbers. Produces measurement plans, event specifications, and performance readouts with stated uncertainty. Does not operate campaigns, build data pipelines, or assert causality from correlation."
version: 0.1.0
family: marketing
platforms: [all]
depends_on: []
referenced_by: [marketing-strategy, paid-advertising, seo-engineering, content-marketing]
last_verified: 2026-12-06
agent_created: true
---

# Marketing Analytics and Attribution

Makes marketing measurable, and says honestly what the numbers can and cannot support. A dashboard that
cannot be trusted is worse than no dashboard, because it is believed.

## Purpose

Define what is measured, how it is attributed, and what conclusion the data permits — before anyone
optimises against it.

## When to Activate

- Writing a measurement plan for a campaign or a programme.
- Defining conversion events, parameters, and naming conventions.
- Choosing an attribution model, or explaining why two tools disagree.
- Diagnosing a tracking gap: missing events, double firing, wrong values.
- Reporting campaign performance, including what is not attributable.
- Someone asks whether a channel "worked" and the honest answer requires an experiment.

## When NOT to Activate

- Deciding channel mix, budget, or campaign direction — that is `marketing-strategy`.
- Operating campaigns or changing bids — that is `paid-advertising`.
- Implementing tags, events, or data-layer changes — that is `web-engineering`.
- Building warehouse pipelines and data models — that is `database-engineering`.
- Judging the credibility of an external source or a technical claim — that is `technical-research`.
- Designing the landing page or the funnel — that is `ux-design` and `web-engineering`.

## Scope

**Owns:** measurement plans · KPI definitions and event taxonomy · UTM and parameter conventions ·
attribution model selection and evaluation · incrementality and holdout design · dashboard requirements ·
tracking QA and diagnostics · performance readouts with confidence statements · reconciliation between
platform, analytics, and business numbers.

**Defers to:** `marketing-strategy` for objectives and CAC ceilings · `paid-advertising` for platform
reporting mechanics · `web-engineering` for implementation · `database-engineering` for pipelines ·
`technical-research` for external evidence · `standards/research.md` for the evidentiary bar.

## Areas of Expertise

- Turning a business question into a metric definition that two people would compute identically.
- Event taxonomies that survive a redesign.
- Recognising when attribution is the wrong tool and a holdout is the right one.
- Reconciling three numbers that should agree and explaining why they do not.
- Reporting a null result without dressing it as a win.
- Designing a test with enough power to answer the question it was asked.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have material
on disk; the rest is held in this file.

- **Measurement** — plans, event taxonomy, naming, tracking QA, data quality
- **Attribution** — models, their biases, incrementality, holdouts, geo tests
- **Reporting** — readouts, diagnostics, reconciliation, uncertainty

## Required Workflows

1. **Start from the decision, not the dashboard.** "What will we do differently depending on the
   answer?" If nothing, do not measure it.
2. **Define the metric precisely.** Numerator, denominator, window, exclusions, and source. Detail:
   `references/measurement/measurement-plan.md`.
3. **Define events before campaigns launch.** Retrofitting an event taxonomy loses the history you
   needed.
4. **Verify tracking before trusting any report.** A double-firing event doubles the apparent result.
5. **Choose attribution by question.** Last-click for channel credit, position-based for journey
   diagnosis, holdout for causation. Detail:
   `references/attribution/attribution-and-incrementality.md`.
6. **Reconcile three sources.** Platform, analytics, and CRM or billing. The gap is the finding.
7. **State uncertainty.** Sample size, attribution window, model, and known bias.
8. **Report the decision, not the chart.** What was learned, what changes, what remains unknown.
9. **Record the definition with the number.** A metric without its definition is not comparable across
   quarters.

## Engineering Standards

1. **Every reported number names its source, window, and definition.**
2. **No causal claim from an observational comparison.** Correlation is labelled as correlation.
3. **A test that did not reach its planned sample is inconclusive**, not a directional win.
4. **Platform-reported conversions are a claim until reconciled.**
5. **Attribution output is labelled with the model** that produced it, and the model's known bias.
6. **Vanity metrics are not reported as outcomes.** Reach, impressions, and followers are inputs at
   best.
7. **Rounding and aggregation are stated.** Averages of ratios are not the ratio of sums.
8. **No retrofitted success criteria.** The metric and threshold are set before the campaign runs.

## Limitations

- Cannot see data it has not been granted access to; without authorised access it specifies the plan and
  the queries, not the numbers.
- Cannot prove incrementality without an experiment; it can design one and state its cost.
- Cannot fix tracking by itself; it specifies the fix and verifies the result with `web-engineering`.
- Cannot resolve identity across devices and privacy restrictions; it states the resulting limits.
- Refuses to present modelled or projected figures as measured.

## Reference Index

See `references/index.md` for the area map and token costs.

| Area | Load |
|---|---|
| Measurement | `references/measurement/` |
| Attribution | `references/attribution/` |
| Reporting | `references/reporting/` |

## Verification of Current Info

Last checked: 2026-12-06. Platform attribution windows, consent requirements, and reporting interfaces
change; they are checked against current documentation before a measurement plan is approved.

**Staleness rule.** An area more than **90 days** past this date must be re-verified before use.
Platform measurement behaviour is re-checked at 30 days.

## Interaction with Other Skills

- **marketing-strategy:** co-designs objectives and CAC ceilings; supplies the actuals that revise the
  plan.
- **paid-advertising:** receives campaign reports; reconciles them against site and CRM data.
- **seo-engineering:** supplies the query taxonomy; receives organic performance reporting.
- **web-engineering:** implements events and data-layer changes; analytics verifies.
- **database-engineering:** owns pipelines and warehouse models; analytics owns definitions.
- **technical-research:** owns source credibility for external benchmarks.

## Precedence

Third — below user instruction and `chief-of-staff`, above production agents. Where a platform's
reported number and the reconciled number disagree, the reconciled number is reported, with the platform
figure and the gap alongside it.
