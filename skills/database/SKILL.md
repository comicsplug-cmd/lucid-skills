---
name: database
lucid: domain
description: |
  Relational data: schema design, types, indexing, query plans, N+1, transactions, migrations, partitioning, pooling, replication, backup, retention, full-text search. Use when modelling tables, diagnosing a slow query, planning a migration, or choosing a consistency trade-off. Not for: API shape, application-level caching, or analytics event design.
agent_created: true
---

# Database

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (13)

| Component | Principles | Knowledge |
|---|---|---|
| [Backup](Backup/Backup.md) | 5 | 2 |
| [Data Retention](Data Retention/Data Retention.md) | 5 | 2 |
| [Full Text Search](Full Text Search/Full Text Search.md) | 5 | 2 |
| [Indexing](Indexing/Indexing.md) | 5 | 2 |
| [Migrations](Migrations/Migrations.md) | 5 | 4 |
| [N Plus One](N Plus One/N Plus One.md) | 5 | 2 |
| [Partitioning](Partitioning/Partitioning.md) | 5 | 2 |
| [Pooling](Pooling/Pooling.md) | 5 | 3 |
| [Query Plans](Query Plans/Query Plans.md) | 5 | 4 |
| [Replication](Replication/Replication.md) | 5 | 4 |
| [Schema Design](Schema Design/Schema Design.md) | 6 | 4 |
| [Transactions](Transactions/Transactions.md) | 5 | 4 |
| [Types](Types/Types.md) | 5 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
