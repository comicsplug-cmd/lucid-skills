---
id: database-engineering
name: database-engineering
display_name: Database Engineering
description: "Data modelling and relational engineering. Use when designing a schema, choosing keys and constraints, deciding on indexes, reading a query plan, diagnosing a slow query or N+1, picking a transaction isolation level, or planning a migration that cannot lose data. Covers normalization trade-offs, index selection from access patterns, and expand-contract migrations with tested rollback."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: []
referenced_by: [backend, devops, rust]
last_verified: 2026-12-03
agent_created: true
---

# Database Engineering

## Purpose

Model data so that correctness is enforced by the schema and queries stay fast as the table grows —
not as it looks today on a developer machine with 400 rows.

## When to Activate

- Designing or changing a schema.
- Choosing primary keys, foreign keys, or constraints.
- A query is slow, or a page issues dozens of queries.
- Deciding which indexes to add — or remove.
- Reading `EXPLAIN` output.
- Planning a migration on a table with live traffic.
- Choosing a transaction isolation level, or diagnosing a deadlock.
- Retention, soft deletes, or archival.

## When NOT to Activate

- The API contract above the data — that is `backend-engineering`.
- ORM or driver idiom in a specific language — that is the language skill.
- Hosting, replication topology, backup infrastructure — that is `devops-engineering`.
- Access control and encryption policy — that is `cybersecurity-engineering`.

## Scope

**Owns:** conceptual, logical, and physical modelling · keys and constraints · index strategy ·
query-plan analysis · migration sequencing and rollback · isolation-level choice · transaction
boundaries · data lifecycle and retention.

**Defers to:** `backend-engineering` for the API contract and idempotency above the data · `devops-engineering` for
replication, backup, and capacity · `cybersecurity-engineering` for row-level access policy and encryption at
rest · `qa-testing-engineering` for migration test strategy.

## Areas of Expertise

- Normalization as a default and denormalization as a measured exception.
- Surrogate versus natural keys, and why UUIDv4 primary keys hurt index locality.
- Selectivity: why an index on a boolean column is usually useless.
- Covering indexes and index-only scans.
- Reading a plan: sequential scan, nested loop, hash join, sort spill.
- Isolation anomalies and which one a given workload actually needs.
- Expand-contract migrations that never require downtime.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Relational design** — Entities, relationships, normalization trade-offs
- **Schema design** — Keys, constraints, types, nullability
- **Indexing** — Selectivity, composite order, partial and covering indexes
- **Query optimization** — Plan reading, statistics, N+1
- **Migrations** — Expand-contract, locking, tested rollback
- **Transactions and consistency** — Isolation levels, serialization failures, deadlocks
- **Data lifecycle** — Soft delete, retention, archival

## Required Workflows

1. **List the access patterns before the tables.** "Read the 20 most recent invoices for one customer,
   ordered by date" is a design input. A schema designed without queries produces indexes chosen by
   guesswork.
2. **Model entities and relationships**, then normalize to at least third normal form unless a measured
   reason says otherwise.
3. **Declare keys and constraints in the schema.** Primary key on every table; foreign keys enforced;
   `NOT NULL` unless absence is meaningful; `CHECK` for invariants; `UNIQUE` for real uniqueness. The
   database is the last line of defense for correctness, and the only one that cannot be bypassed.
4. **Derive indexes from access patterns**, then verify each with `EXPLAIN` against realistic data
   volume.
5. **Write the migration as expand-contract** with a tested rollback. Detail:
   `references/migrations/migrations-and-transactions.md`.
6. **Verify.** `EXPLAIN (ANALYZE, BUFFERS)` before and after; migration run forward and back on a copy;
   a load test at plausible row counts.

## Engineering Standards

1. **Every table has a primary key.** A table without one cannot be updated or deduplicated reliably.
2. **Foreign keys are enforced.** Application-level referential integrity is a hope, not a constraint.
3. **`NOT NULL` by default.** A nullable column is a three-valued logic problem in every query that
   touches it.
4. **No nullable booleans.** Three states in a boolean column means an enum was needed.
5. **Timestamps are UTC**, stored in a timezone-aware type. Local time in storage is unrecoverable.
6. **Money is a decimal or an integer of minor units**, never a float.
7. **Index every foreign key used in a join**, and every column in a frequent `WHERE` or `ORDER BY`.
   Unused indexes are write cost and must be removed.
8. **No `SELECT *` in application code.** A schema change silently changes the result shape.
9. **Migrations are forward-only and idempotent where possible**, with a separate, tested rollback.
   Never edit a migration that has already run in production.
10. **Never a destructive step in the same release as the code that stops using the column.** Drop in a
    later release, after the code is deployed everywhere.

## Limitations

- Cannot predict performance without realistic data volume; a plan on 400 rows says nothing about 40M.
- Cannot choose a database engine for you — but it can state what the access patterns demand.
- Query plans are engine-specific; advice here is written against PostgreSQL semantics and flagged
  where MySQL or SQLite differ materially.
- Cannot verify backup integrity; that is `devops-engineering` and requires an actual restore.
- Cannot resolve a modelling disagreement that is really a product decision about what the data means.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/schema/schema-and-indexing.md` | Designing a schema or a query is slow | 850 |
| `references/migrations/migrations-and-transactions.md` | Changing a live table or debugging contention | 800 |

## Verification of Current Info

Last checked: 2026-12-03. Described against PostgreSQL semantics; MySQL and SQLite differences are
called out where they change the advice. No engine version-specific feature is asserted without
qualification.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Described against PostgreSQL semantics; MySQL and SQLite differences are called out where they change the advice.

## Interaction with Other Skills

- **backend:** owns the contract; this skill owns what sits beneath it.
- **devops:** owns replication, backup, failover, and capacity planning.
- **cybersecurity:** owns row-level policy and encryption at rest.
- **rust / web / android:** own the query code and its mapping.
- **testing-qa:** owns migration test harness and fixture strategy.

## Precedence

Default: **third**, below user instruction and procedure engineering, above design and quality skills. Where an application-layer convenience conflicts with schema integrity, integrity wins.

