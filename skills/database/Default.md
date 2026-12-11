---
type: principle
priority: consult
---

# Default

**The default answer is the average answer, and the average answer is not shipped.**

The first answer that comes to mind is the average of everything already made in this craft, and it feels right because it is familiar. Name that default in one line before acting. Then name its well-known opposite: that is the second answer, and it is a default too. Refuse both unless the case truly asks for one, and move instead to a third answer that comes from a fact of this case — its project, audience, constraints or odd details. A choice that could only belong here is the goal; a choice that could belong anywhere is the default wearing new clothes. Do not swap one cliche for its opposite, and do not treat the escape as a habit: if the move you are making is the move you made last time, it is a default now. This loop governs only choices left open. Where no choice is open, or the user asked for the plain standard version, it passes silently. In this domain the loop is consulted at judgement points, above the floors named in the table below. The principles are divided between floors, which are never traded away, and guidance, which describes the standard treatment. Where a choice is genuinely open, name the default in one line, check it against the facts of this case, and move only where a case reason says to; concluding that the standard choice is right is a valid outcome when the reason is this case's, stated in one sentence.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Backup](Backup/Backup.md) | The standard treatment (Correlated Copies: A second copy of the same failure is not a backup.) — until the bend: The restore is faster than the target but the verification is not — a restore nobody checked is a hypothesis. | The component's floors; its bend states where the standard gives |
| [Data Retention](Data Retention/Data Retention.md) | The standard treatment (Batched Delete: One large delete is a transaction, not a cleanup.) — until the bend: The derived copies outlive the source — search, cache and warehouse each carry their own deletion problem. | The component's floors; its bend states where the standard gives |
| [Full Text Search](Full Text Search/Full Text Search.md) | The standard treatment (Approximate Matching: Approximate matching needs its own index.) — until the bend: The catalogue is multi-language — one configuration stems every row and half the corpus matches nothing. | The component's floors; its bend states where the standard gives |
| [Indexing](Indexing/Indexing.md) | The standard treatment (Covering Index: A covering index trades space for a heap visit.) — until the bend: The table is small or the column is low-cardinality — the planner ignores the index and you pay for the writes. | The component's floors; its bend states where the standard gives |
| [Migrations](Migrations/Migrations.md) | The standard treatment (Atomic Deploy: A deploy is not atomic across instances.) — until the bend: The deploy is not atomic across instances — old and new code run against both schemas, and the expand step is the design. | The component's floors; its bend states where the standard gives |
| [N Plus One](N Plus One/N Plus One.md) | The standard treatment (Aggregate: A high-frequency fingerprint is visible in aggregate.) — until the bend: The ORM batches by default — the count is constant and the cost is a huge IN list, not a loop. | The component's floors; its bend states where the standard gives |
| [Partitioning](Partitioning/Partitioning.md) | The standard treatment (Default Partition: A default partition is where unplanned data hides.) — until the bend: The query omits the partition key — every partition is scanned and the table is slower than before. | The component's floors; its bend states where the standard gives |
| [Pooling](Pooling/Pooling.md) | The standard treatment (Connection: A connection is a scarce server process, not a client convenience.) — until the bend: The compute is serverless — every invocation wants a connection and no pool size survives that. | The component's floors; its bend states where the standard gives |
| [Query Plans](Query Plans/Query Plans.md) | The standard treatment (Deepest Node: The deepest expensive node usually owns the time.) — until the bend: The plan is estimated, not measured — the row count is a guess from stale statistics and ANALYZE changes the answer. | The component's floors; its bend states where the standard gives |
| [Replication](Replication/Replication.md) | The standard treatment (Failover: An untested failover is a plan, not a capability.) — until the bend: The write and the read sit in different transactions — read-your-writes needs the LSN, not a time window. | The component's floors; its bend states where the standard gives |
| [Schema Design](Schema Design/Schema Design.md) | The standard treatment (Admitted Value: A type that admits the wrong value is a bug deferred.) — until the bend: The invariant spans two tables — no constraint expresses it and the application is the only enforcement. | The component's floors; its bend states where the standard gives |
| [Transactions](Transactions/Transactions.md) | The standard treatment (Accepted Anomalies: An isolation level is a list of anomalies you have chosen to accept.) — until the bend: The anomaly is write skew — serialisable or an explicit lock is the only fix, and the isolation level then costs retries. | The component's floors; its bend states where the standard gives |
| [Types](Types/Types.md) | The standard treatment (Currency Scale: A scale is a claim about the currency.) — until the bend: The currency has no minor unit — a two-decimal column loses the yen, and a numeric with no scale loses the cent. | The component's floors; its bend states where the standard gives |

→ Consult this principle at every judgement point in this domain: name the default, check it against the floors below and the facts of this case, and keep or move from it for a stated case reason.

Stated by [Database](SKILL.md).
