---
name: data-engineering
lucid: domain
description: |
  Moving and transforming data: ingestion from sources, pipeline transformation, orchestration and scheduling, batch versus streaming, data contracts and schema declarations, warehouse modelling, incremental loads, backfills and re-runs, and data quality checks in pipelines. Use when data must get from a source system into a warehouse or another system reliably. Not for: storing and querying data (database), measuring product behaviour (analytics), or HTTP service behaviour (backend).
agent_created: true
---

# Data Engineering

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (8)

| Component | Principles | Knowledge |
|---|---|---|
| [Ingestion](Ingestion/Ingestion.md) | 3 | 2 |
| [Transformation](Transformation/Transformation.md) | 3 | 2 |
| [Orchestration](Orchestration/Orchestration.md) | 3 | 2 |
| [Batch and Streaming](Batch and Streaming/Batch and Streaming.md) | 3 | 2 |
| [Data Contracts](Data Contracts/Data Contracts.md) | 3 | 2 |
| [Warehouse Modeling](Warehouse Modeling/Warehouse Modeling.md) | 3 | 3 |
| [Backfills and Idempotency](Backfills and Idempotency/Backfills and Idempotency.md) | 3 | 2 |
| [Data Quality in Pipelines](Data Quality in Pipelines/Data Quality in Pipelines.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where a standard pipeline shape fits the volume and freshness need, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
