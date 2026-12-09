---
id: query-plans
component: query-plans
domain: database
summary: Read the plan before changing the query, and name the slow node.
load_when: A query is slow, or a query got slower after a deploy — "this query takes ten seconds".
bends_when: the plan is estimated, not measured — the row count is a guess from stale statistics and `ANALYZE` changes the answer
sources: [pg-explain, pg-docs, brentozar, use-index-luke]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**An estimate is a belief, not an observation.** `EXPLAIN` derives row counts from statistics that can be hours stale, so the plan it shows is the one the planner expected. → Use `EXPLAIN (ANALYZE, BUFFERS)` when the question is about real time.

**The deepest expensive node usually owns the time.** Time accumulates up the plan tree, so the highest-cost line at the top is often the parent of the problem rather than the cause. → Read the plan bottom-up.

**A large estimate gap is a statistics problem first.** A planner choosing a nested loop on one estimated row and nine hundred thousand actual rows made its decision on a fiction. → Refresh statistics before rewriting the query.

**Time spent is not distributed like cost.** A query running twice a day matters less than a 400ms query running ten thousand times. → Rank work by total time, not by the worst single plan.

**A hint that helps proves the estimate was wrong.** Disabling sequential scans changes the plan only because the planner believed a false row count. → Treat the hint as a diagnosis and fix the statistics.

## What good looks like

You can point at the one plan node that owns the time, and say why.

## How to

1. Use `EXPLAIN (ANALYZE, BUFFERS)` — actual time and rows, plus cache against disk. Without both you
   are reading an estimate.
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

5. Fix the access path before the SQL. Most slow queries are a missing index, not bad SQL.

## Worked example

```
Nested Loop  (cost=0.43..184203.11 rows=1 width=48) (actual time=0.09..4210.55 rows=3 loops=1)
  ->  Seq Scan on invoice  (cost=0.00..15421.00 rows=500000 width=8) (actual time=0.02..180.11 rows=500000)
        Filter: (status = 'open')
        Rows Removed by Filter: 480000
  ->  Index Scan on payment  (cost=0.43..0.34 rows=1 width=40) (actual time=0.008..0.008 rows=0 loops=500000)
```

500,000 loops to return 3 rows. The fix is not the join — a partial index on
`invoice (status) WHERE status = 'open'` cuts the outer set.

## Variations

- **`auto_explain`** logs plans over a threshold, catching the slow path in production, where you cannot
  `EXPLAIN` the session.
- **Plan changed after a deploy with no code change** — statistics or a distribution shift. Check
  `pg_statistic` freshness.
- **`SET enable_seqscan = off`** tests a hypothesis, never a fix. If the plan improves, the statistics
  are wrong.

## Where this bends

Assumes the estimate is the measurement. `EXPLAIN` reports what the planner believes from statistics that may
be hours stale, and `EXPLAIN ANALYZE` runs the query you were trying to avoid. `pg-explain`

## Signals you got it wrong

- Optimising a query that runs twice a day while a 400ms query runs 10,000 times.
- Estimated rows 1, actual rows 900,000 — the planner chose the plan on a fiction.
- Adding an index the plan ignores, and concluding indexes do not help.
- Reading top-down and tuning the highest-cost node — the parent's estimate, not the cause.
