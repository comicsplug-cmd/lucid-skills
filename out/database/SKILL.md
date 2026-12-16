---
name: database
lucid: domain
agent_created: true
description: |
  Relational data: schema design, types, indexing, query plans, transactions, migrations, partitioning, pooling, replication, backup and retention. MANDATORY: consult before modelling tables, diagnosing a slow query, planning a migration or choosing a consistency trade-off. Trigger immediately for: normalization and constraints, numeric and timestamp types, index selection and covering indexes, EXPLAIN and row estimates, isolation levels and serialization failures, N+1 queries, zero-downtime migrations, partition pruning, connection pooling, replication lag and failover, PITR backups and restore drills, deletes, VACUUM and erasure deadlines, full text search and trigram matching. DO NOT trigger for: API shape (backend), application-level caching (web), analytics event design (analytics), infrastructure provisioning (devops).
---

database | laws per component | guide lookup: lucid guide show database/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Backup: RPO, RTO, Restore Drill, Tested Window, Correlated Copies
Data Retention: Deletion Deadline, Slowest Copy, Batched Delete, Metadata Deletion, Implicit Lifetime
Full Text Search: Typed Query, Ranking, Stemmer, Approximate Matching, Scan Cost
Indexing: Query Shape, Covering Index, Expression Index, Planner Check, Unread Index
Migrations: Expand-Contract, Lock Duration, Batch, Rollback Plan, Both Schemas
N Plus One: Query Count, Eager Loading, Aggregate, Round Trip, Correct Results
Partitioning: Pruning, Literal Predicate, Default Partition, Partition Count, Metadata Deletion
Pooling: Pool Size, Held Time, Sum of Pools, Long-Lived Process
Query Plans: Deepest Node, Estimate vs Actual, Statistics, Hint Cost, Time Distribution
Replication: Lag, Read-Your-Writes, Failover, Replica Slot
Schema Design: Normalization, Foreign Key, Constraint Rule, Nullability, Spanning Invariant, Admitted Value
Transactions: Isolation Boundary, Write Skew, Accepted Anomalies, Lock Latency, Serialization Failure
Types: Decimal Precision, Currency Scale, Time Zone, Type Commitment, Filtered Field

GUIDES
backup/tested-restore = Set RPO and RTO, then rehearse the restore
data-retention/erasure-with-a-deadline = Erase against a deadline and delete as metadata
full-text-search/index-for-the-search = Parse user text, rank deliberately, index the matching
indexing/index-for-the-predicate = Index the predicate's exact expression and read the plan
migrations/expand-migrate-contract = Expand, migrate, contract with a tested rollback
n-plus-one/eliminate-the-loop = Find the N+1 in aggregate and batch it away
partitioning/prune-and-drop = Partition for pruning and drop as metadata
pooling/budget-the-connections = Budget connections across every pool and shorten holds
query-plans/compare-estimate-and-actual = Read the deepest expensive node and compare row estimates
replication/read-your-writes-and-rehearse = Measure staleness in time and rehearse failover
schema-design/constraints-not-conventions = Store each fact once and let constraints carry the rules
transactions/choose-the-anomalies = Choose the isolation level by its anomalies and retry
types/exact-money-zoned-time = Store exact money, zoned instants and filterable columns

PAYLOADS
lucid laws database/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show database/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
