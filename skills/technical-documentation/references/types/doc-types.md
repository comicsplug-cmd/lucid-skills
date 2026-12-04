# Document Types

## The four reader needs

| Need | Type | Reader's state | Success looks like |
|---|---|---|---|
| **Learning** | Tutorial | "I want to understand this by doing it" | They completed something and understood why |
| **Doing** | How-to guide | "I have a task and I know roughly what I want" | They finished the task |
| **Looking up** | Reference | "I know what I need, tell me the details" | They found the exact answer fast |
| **Understanding** | Explanation | "I want to know why it works this way" | They can reason about new cases |

Mixing them is the most common documentation failure. A reference page that starts with a tutorial wastes
the expert's time; a tutorial that interrupts itself with exhaustive options loses the beginner.

## README

The README answers four questions in the first screen:

1. **What is this?** One sentence, in the reader's vocabulary.
2. **Does it solve my problem?** The problem it addresses, not the technology it uses.
3. **How do I start?** A copy-pasteable command that produces a visible result.
4. **Where do I go next?** Links to the guide, the reference, and the support channel.

```markdown
# Project Name

One sentence on what this is and who it is for.

## Why

The problem it solves, in two or three sentences. Skip the history.

## Install

```bash
<one command>
```

## Use

```bash
<one command that produces output>
```

## Documentation

- [Guide](docs/guide.md) — for a first real task
- [Reference](docs/reference.md) — every option
- [Architecture](docs/architecture.md) — why it is built this way

## License

MIT
```

Do not open with badges, a table of contents, or a feature list. The reader has one question: is this for
me?

## Architecture Decision Record

```markdown
# 0007 — Use a queue between ingestion and processing

- **Status:** accepted · 2026-12-03
- **Deciders:** <names>
- **Supersedes:** —

## Context

What forced a decision: the constraint, the scale, the deadline, the incident.
State the constraint that would have to change for this decision to be revisited.

## Options considered

1. **Synchronous processing** — simplest; blocks the request for 40s at p99.
2. **Queue with a worker** — adds a component; request returns in 80ms.
3. **Batch nightly** — cheapest; results are a day stale, unacceptable for this feature.

## Decision

Option 2. The request path cannot carry the latency, and staleness is a product problem.

## Consequences

- A new deployable, a new failure mode (queue backlog), a new alert.
- Ordering is per-key, not global.
- Revisit if p99 processing drops below 200ms, at which point option 1 becomes viable.
```

The two sections people skip are the ones that matter: **the constraint** and **the revisit condition**.
Without them an ADR is a diary entry, and nobody can tell whether it is still valid.

## Runbook

Written for a tired person under time pressure.

```markdown
# Alert: ingestion backlog > 10 minutes

## What this means
Events are queued but not processed. Users see stale data. Nothing is lost yet.

## Check first
1. `kubectl get pods -l app=worker` — are workers running?
2. `SELECT count(*) FROM events WHERE processed_at IS NULL` — how deep is the backlog?
3. Worker logs for `OOMKilled` or `connection refused`.

## Decide
- Workers down → restart; if they crash again, see "worker crash loop" below.
- Backlog growing but workers up → scale: `kubectl scale deploy/worker --replicas=8`.
- Database refusing connections → this is a SEV2; page the database owner.

## Mitigate
Roll back: `kubectl rollout undo deploy/worker`.

## Do not
Do not delete rows from `events` to reduce the backlog. They are the customer's data.
```

Every runbook has: what it means, check first, decide, mitigate, and **what not to do**. The last one
prevents the most damage.

## API reference

Per endpoint, in this order:

1. Method and path.
2. One sentence of purpose.
3. Parameters: name, type, required, constraints, default.
4. Request example — real, runnable.
5. Response example, including the error shape.
6. Error codes specific to this endpoint.
7. Notes: rate limits, idempotency, pagination.

Reference is lookup, not teaching. No narrative, no motivation — link to the guide for that.

## Changelog

```markdown
## [2.3.0] — 2026-12-03

### Added
- Bulk export of invoices as CSV (#412). Large exports stream; no timeout.

### Changed
- `GET /invoices` now defaults to 50 items per page, down from 100. Pass `limit` to override.

### Fixed
- Retrying a failed payment no longer creates a duplicate invoice (#408).

### Deprecated
- `GET /invoices/all` — use pagination. Removal in 3.0.
```

Written for the reader: what changes for them, and what they must do. "Refactored the invoice module" is
not a changelog entry — it is a commit message.
