---
id: query-plans
component: query-plans
domain: database
summary: Read the plan before changing the query, and name the slow node.
load_when: A query is slow, or a query got slower after a deploy — "this query takes ten seconds".
sources: [pg-explain, pg-docs]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

You can point at the one plan node that owns the time, and say why: a sequential scan on a large table, a
nested loop over a big outer set, or a sort spilling to disk.

## How to

1. Use `EXPLAIN (ANALYZE, BUFFERS)` — actual time and rows, plus cache hits against disk reads. Without
   both you are reading an estimate.
2. Read **bottom-up**. Leaves are table access and time accumulates upward, so the deepest expensive node
   is usually the cause.
3. Compare estimated against actual rows. A large gap means stale statistics — `ANALYZE` first, then
   consider the query.
4. Learn the four nodes that matter:

   | Node | Means | Fixed by |
   |---|---|---|
   | `Seq Scan`, big table | no usable index | index, or drop a function on the column |
   | `Nested Loop`, big outer set | O(n·m) join | index the inner side, or hash join |
   | `Sort` / `external merge` | spilled to disk | more `work_mem`, or an index giving order |
   | `Rows Removed by Filter` | index found candidates, most rejected | a more selective index |

5. Fix the access path before the SQL text. Most slow queries are a missing index, not bad SQL.

## Worked example

```
Nested Loop  (cost=0.43..184203.11 rows=1 width=48) (actual time=0.09..4210.55 rows=3 loops=1)
  ->  Seq Scan on invoice  (cost=0.00..15421.00 rows=500000 width=8) (actual time=0.02..180.11 rows=500000)
        Filter: (status = 'open')
        Rows Removed by Filter: 480000
  ->  Index Scan on payment  (cost=0.43..0.34 rows=1 width=40) (actual time=0.008..0.008 rows=0 loops=500000)
```

500,000 loops to return 3 rows. The fix is not the join — it is a partial index on
`invoice (status) WHERE status = 'open'`, cutting the outer set to the rows that matter.

## Variations

- **`auto_explain`** logs plans over a threshold, catching the slow path in production where you cannot
  `EXPLAIN` the offending session.
- **Plan changed after a deploy with no code change** — statistics or a distribution shift. Check
  `pg_statistic` freshness before rewriting SQL.
- **`SET enable_seqscan = off`** to test a hypothesis, never as a fix. If the plan improves, the statistics
  are wrong, not the planner.

## Signals you got it wrong

- Optimising a query that runs twice a day while a 400ms query runs 10,000 times.
- Estimated rows 1, actual rows 900,000 — the planner chose the plan on a fiction.
- Adding an index the plan does not use, and concluding indexes do not help.
- Reading top-down and tuning the highest-cost node, which is the parent's estimate, not the cause.
