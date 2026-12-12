---
type: principle
priority: consult
---

# Default

**The average pipeline is a script somebody runs by hand, and the average pipeline fails the first time its author is away.**

The first pipeline that comes to mind is a script, a cron entry and a folder of extracts, ordered by habit and held together by its author's memory. Name that default in one line before building. Then name its well-known opposite — everything managed, nothing operated, a platform bought to avoid thinking about data movement at all — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any team, and it fails the same way. Move instead to a third answer from a fact of this case: the volume arriving, the freshness the consumers need, the failure cost of a day's stale data, the size of the team awake to run it. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where the boring standard pipeline is correct it passes silently. A pipeline whose every step can be re-run by a stranger is the goal; a pipeline only its author dares to touch is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different team's data? Is this the script again with better names? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Ingestion](Ingestion/Ingestion.md) | Files dropped in a folder and read by hope | Declared sources with freshness stated
| [Transformation](Transformation/Transformation.md) | SQL living in cron scripts and notebooks | Named models over declared inputs
| [Orchestration](Orchestration/Orchestration.md) | A shell script whose order lives in its author's head | Explicit graph and declared schedules
| [Batch and Streaming](Batch and Streaming/Batch and Streaming.md) | Everything nightly batch, or everything streaming | Bound declared; shape chosen by freshness need
| [Data Contracts](Data Contracts/Data Contracts.md) | Downstream code discovers the schema by breaking | Schema and assertions at the boundary
| [Warehouse Modeling](Warehouse Modeling/Warehouse Modeling.md) | Source tables copied across and overwritten | Grain stated; history as slowly changing dimensions
| [Backfills and Idempotency](Backfills and Idempotency/Backfills and Idempotency.md) | Re-running a load appends duplicates | Keyed loads, processed windows, bounded backfills
| [Data Quality in Pipelines](Data Quality in Pipelines/Data Quality in Pipelines.md) | Dashboards are the test suite | Assertions every run; promotion gated on green

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Data Engineering](SKILL.md).
