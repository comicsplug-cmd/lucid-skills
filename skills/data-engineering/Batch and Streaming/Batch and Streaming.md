---
type: component
domain: data-engineering
---

# Batch and Streaming

## Principles (3)

- [Same Shape](Principles/Same Shape.md)
- [Bounded Means Done](Principles/Bounded Means Done.md)
- [Incremental by Default](Principles/Incremental by Default.md)

## Knowledge


### Standards

- [Apache Beam: Batch and Streaming](Knowledge/Standards/beam-batch-streaming.md)

### Practitioner

- [dbt Docs: Incremental Models](Knowledge/Practitioner/dbt-incremental.md)

## Where this bends

A backfill over an unbounded source bends bounded-means-done; bound the backfill by its time window and finish it like a batch, with a stated end.

→ [dbt Docs: Incremental Models](Knowledge/Practitioner/dbt-incremental.md)

