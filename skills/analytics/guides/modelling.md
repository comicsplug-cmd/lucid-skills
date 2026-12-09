---
id: modelling
component: modelling
domain: analytics
summary: Define each metric once in the semantic layer, and state the grain in the model's name.
load_when: Two dashboards disagree, or a warehouse is being laid out — "finance says 1,204 orders and the dashboard says 1,187".
bends_when: two source systems disagree about the same entity — the model must pick one, and the pick is a business decision
sources: [locallyoptimistic, dbt-blog, consumption]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A fan-out join is a silent multiplication.** Joining two one-row-per-order tables on a non-unique key doubles revenue and the chart still renders. → Name the grain in the model and test uniqueness on its key.

**A definition written twice will diverge.** A metric in a transformation model and the same metric in a BI tool are two pieces of business logic that drift independently. → Give each metric one home in the semantic layer and have every consumer read from it.

**Layers exist to keep a change local.** Staging models mirror sources, intermediate models join, and marts serve a business domain; a mart joined to staging bypasses the seam and propagates every source change. → Keep the layers and put business logic in models rather than in the query.

**A source disagreement is a business decision wearing a data costume.** Two systems can each be internally correct while describing the same entity differently, and no transformation reconciles them without choosing one. → Name the authoritative source explicitly and record who made the choice.

**A renamed column breaks every downstream chart at once.** Consumers depend on the shape, so a breaking change is a coordinated event rather than a local edit. → Version breaking changes, announce them, and document grain, owner and source beside every model.

## What good looks like

One definition per metric, written once in code, and every dashboard reads from it. A model's name states its grain, so a join cannot silently fan out rows. Two teams asking the same question get the same number.

## How to

1. Layer the warehouse: staging (one model per source table, renamed and typed), intermediate (joins, not exposed), marts (one per business domain, consumed by BI).
2. Define each metric once, in the semantic layer, including its filters. "Active user" needs a window, an event and an exclusion — two dashboards with two definitions is a governance failure wearing a modelling costume.
3. State the grain in the model name (`fct_orders`, one row per order; `fct_user_days`, one row per user per day). A model whose grain is unstated will be joined wrongly.
4. Keep business logic in models and metric definitions in the semantic layer; logic split across both is where the second definition appears.
5. Test the grain: uniqueness on the key, not-null on the timestamp, referential integrity on every join, and freshness per source. A fan-out join doubles revenue quietly.
6. Document each model with grain, owner and source. A table nobody can explain becomes a table nobody trusts, and then a spreadsheet.
7. Version breaking changes and announce them. A renamed column breaks every downstream chart at the same moment.

## Worked example

```
staging.stg_orders          raw → typed, one row per order
marts.fct_orders            one row per order, joined to customer
marts.fct_user_days         one row per user per day
semantic: revenue = sum(fct_orders.total) where status != 'refunded'
```

## Variations

- **Star schemas** keep facts and dimensions separate and are easy for BI tools to navigate; wide tables are faster to query and harder to keep consistent.
- **Data vault** suits many sources with heavy audit requirements, at the cost of more models and more joins.
- **Metric layers in the BI tool** move the definition closer to the consumer and create a second place to define it — pick one home.
- **Streaming models** need the same grain discipline, plus a watermark rule for late events.

## Where this bends

Assumes one source is right. Where two systems disagree about the same entity the model must pick one, and the pick is a business decision, not a data one. `locallyoptimistic`

## Signals you got it wrong

- The same metric defined in three dbt models and one Looker Look.
- A revenue number that doubles after a join, discovered a quarter later.
- Marts joined directly to staging because the intermediate layer "was in the way".
- No tests on the fact table's primary key.
- A column renamed on Friday, and Monday's dashboard showing nulls.
