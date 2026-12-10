---
type: knowledge
kind: example
url: https://www.brentozar.com
---

# Worked example: read a plan before rewriting

```sql
-- 1. measure, do not guess
EXPLAIN (ANALYZE, BUFFERS)
SELECT id FROM orders WHERE customer_id = 42 ORDER BY created_at DESC LIMIT 20;

-- 2. read bottom-up: the deepest expensive node usually owns the time
--    Nested Loop  (actual time=...)
--      -> Seq Scan on orders (actual rows=1 ... est rows=50000)  <-- the gap

-- 3. a large estimate gap is a statistics problem first
ANALYZE orders;

-- 4. re-measure; only then rewrite the query or add the index
```

Rank work by total time, not by the worst single line. A hint that helps is a
diagnosis: the estimate was wrong, so fix the statistics rather than shipping
the hint.

<https://www.brentozar.com>

Cited by [Query Plans](../../Query Plans.md).
