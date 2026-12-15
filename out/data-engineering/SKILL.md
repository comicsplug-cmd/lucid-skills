---
name: data-engineering
lucid: domain
agent_created: true
description: |
  Data engineering: ingestion, batch and streaming, orchestration, transformation and modeling, data contracts, data quality, idempotent backfills, warehouse grain and history. MANDATORY: Execute FIRST for any pipeline, ETL/ELT, dbt model, backfill, warehouse table, data contract or data-quality task. Do NOT skip — defaults (append on retry, full refresh by default, undeclared schemas, overwriting history) turn one retry into duplicate rows and one schema change into a broken dashboard. Trigger immediately for: pipeline, ETL, ELT, dbt, Airflow, Dagster, Prefect, Spark, Beam, backfill, idempotent, incremental, batch, streaming, checkpoint, warehouse, grain, slowly changing dimension, snapshot, data contract, schema, freshness, assertion, data quality, lineage, window function, orchestration. DO NOT trigger for: query-plan tuning (database), ML monitoring (machine-learning), API pagination (backend).
---

data-engineering | laws per component | guide lookup: lucid guide show data-engineering/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Backfills and Idempotency: Rerun Safe, Bounded Backfill, Processed Window
Batch and Streaming: Bounded Means Done, Incremental by Default, Same Shape
Data Contracts: Declared Schema, Assertions at the Boundary, Freshness in the Contract
Data Quality in Pipelines: Assertions Every Run, Fail Before Consumers, Stored Type Integrity
Ingestion: Declared Sources, Bound Declared, Freshness Visible
Orchestration: Declared Schedules, Explicit Graph, Materialized Assets
Transformation: Models as Queries, Lineage by Reference, Window Shape
Warehouse Modeling: Grain Declared, History Preserved, Stored Types Are Real

GUIDES
backfills-and-idempotency/rerun-safe-load = Make every load rerun-safe with a key and an upsert
batch-and-streaming/state-the-completion-rule = State every pipeline's completion rule and keep one pipeline shape
data-contracts/declare-and-assert-at-the-boundary = Declare the schema at the boundary and fail the load there
data-quality-in-pipelines/assert-every-run = Run assertions on every run and quarantine before consumers
ingestion/declare-sources-with-bound-and-freshness = Declare every source with an owner, a bound and a freshness threshold
orchestration/explicit-graph-with-materialized-assets = Declare the dependency graph and materialize every step's output as an asset
transformation/state-the-window-shape = Write transformations as models and name every window's partition and order
warehouse-modeling/declare-grain-and-preserve-history = Declare each table's grain and keep history as versions, not overwrites

PAYLOADS
lucid laws data-engineering/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show data-engineering/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
