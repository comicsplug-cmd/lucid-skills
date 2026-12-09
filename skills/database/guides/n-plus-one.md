---
id: n-plus-one
component: n-plus-one
domain: database
summary: Keep the query count constant per request, not proportional to the rows.
load_when: A page gets slower as the data grows, or a profile shows hundreds of identical queries — "the page gets slower the more rows there are".
bends_when: the ORM batches by default — the count is constant and the cost is a huge `IN` list, not a loop
sources: [pg-docs, use-index-luke]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**Round trips, not query time, are the cost of a loop.** Two hundred one-millisecond queries spend two hundred milliseconds in transit, which no index can remove. → Count queries per request, not just the duration of each.

**Correct results hide the N+1.** Every query returns the right rows, so tests with three fixtures pass and the shape is invisible in the output. → Assert the query count with two different row counts.

**Eager loading can trade a loop for a fan-out.** A join across a one-to-many relation duplicates the parent for every child and can return ten thousand rows for fifty. → Fetch children in one query by parent id and assemble in memory when the join duplicates.

**A constant query count is not a constant cost.** An ORM that batches ten thousand ids into one `IN` list has fixed the count and grown the statement. → Bound the batch size and watch the parameter list as well as the count.

**A high-frequency fingerprint is visible in aggregate.** One statement called millions of times with a tiny mean time is the loop, even when no single call looks slow. → Look at call counts in `pg_stat_statements`.

## What good looks like

A request issues a fixed number of queries — typically one to four — regardless of how many rows it
returns. Doubling the row count does not double the round trips.

## How to

1. Recognise the shape: one query for a list, then one query per row to fetch its relation. The cost is
   not query time but the round trip — 200 queries at 1ms each is 200ms no index will improve.
2. Eager-load the relation in the first query (`JOIN`, or the ORM's `include`/`preload`/`select_related`).
   One query with a join beats 200 with an index.
3. When eager loading would duplicate the parent rows, fetch the children in **one** query by the parent
   ids (`WHERE parent_id = ANY($1)`) and assemble in memory. Two queries, no fan-out.
4. Use a batch loader for GraphQL and similar per-field resolvers: collect the keys requested in one tick,
   issue one query, distribute the results.
5. Assert it in a test. Count queries for a request with 3 rows and with 30; the number should match.
   This is the only reliable regression guard, because the N+1 returns correct data.
6. Watch `pg_stat_statements` for one statement with a call count in the millions and a tiny mean time.
   That is the fingerprint.

## Worked example

```python
# N+1: one query for the list, then one per invoice
invoices = db.query("SELECT * FROM invoice WHERE tenant_id = $1", tenant)
for inv in invoices:
    inv.lines = db.query("SELECT * FROM line WHERE invoice_id = $1", inv.id)   # x N

# two queries, constant
invoices = db.query("SELECT * FROM invoice WHERE tenant_id = $1", tenant)
lines = db.query("SELECT * FROM line WHERE invoice_id = ANY($1)",
                 [i.id for i in invoices])
by_invoice = group_by(lines, "invoice_id")
```

## Variations

- **Join instead of two queries** when the parent row is small and the child set is bounded. One round
  trip, at the cost of duplicate parent columns on the wire.
- **Data loader with a cache** when the same key is requested repeatedly in one request — the cache
  removes the duplicate lookups rather than batching them.
- **Deliberate lazy loading** for a detail view where the relation is genuinely optional. The problem is
  a loop, not laziness.
- **Accepting N+1 on a small bounded set** (a dropdown of 5 items). Optimising it adds a join for no
  measurable gain.

## Where this bends

Assumes the loop is visible. Where the ORM batches the count is constant and the cost is a huge `IN` list. `pg-docs`

## Signals you got it wrong

- Page latency grows linearly with row count while each query is under a millisecond.
- A log showing 200 identical statements differing only in a parameter.
- Eager loading that made it worse — the join fanned out and now returns 10,000 rows for 50.
- A test suite that passes with 3 fixtures and times out with 300 — nobody counted queries.
