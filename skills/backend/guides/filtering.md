---
id: filtering
component: filtering
domain: backend
summary: Give filters a documented grammar over an allowlisted set of fields, and reject what you do not understand.
load_when: A collection endpoint needs search, sort or field selection — "the client wants to filter by status and sort by date".
bends_when: the filter is on a computed value — no index serves it, and the plan is a scan however the grammar is written
sources: [aip-160, rfc9110, husseinnasser]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**An ignored filter is wronger than a rejected one.** A typo that returns the whole collection looks like a valid answer to the caller. → Reject unknown fields with a 400 that names the field.

**A filter is a query plan before it is an API feature.** A grammar can express a predicate that no index can answer, and the database will scan. → Pair each allowed filter with an index and read the plan before shipping it.

**Allowlisting is what makes the grammar safe to expose.** A syntax that reaches any column is both an injection surface and an unbounded scan. → Fix the set of filterable fields and bind every value.

**Pagination inherits the filter's ordering.** A sort with ties gives the cursor no unique place to resume, so the pages disagree. → Make the default sort total by adding a unique tiebreaker.

## What good looks like

The filter grammar is documented, the fields it may touch are a fixed list, and an unknown field is a `400` naming it. Sorting and sparse fieldsets follow the same rules, and every accepted filter has an index that can serve it.

## How to

1. Define the grammar before the fields: `field operator value`, combined with `AND`, with `OR` and `NOT` explicit. AIP-160 is a worked-out reference you can adopt rather than invent.
2. Allowlist filterable and sortable fields. A filter that reaches any column is an injection surface and a guaranteed unindexed scan.
3. Reject unknown fields with `400` and the field name. Silently ignoring a filter returns the wrong rows with a `200`, which is the failure that reaches a customer.
4. Pair every supported filter with an index, and check the plan. A filter on an unindexed column is a table scan wearing a friendly API.
5. Keep the default sort stable and documented — usually `created_at desc, id desc` so pagination has a total order to work from.
6. Validate sparse fieldsets (`fields=id,name`) against the same allowlist, and keep the default set stable so clients do not break when a field is added.
7. Bind parameters. A filter string concatenated into SQL is the shortest path from a feature request to an incident.

## Worked example

```
GET /v1/invoices?filter=status="open" AND total>1000&order_by=-created_at&fields=id,total
```

```
400 {"error":"unknown filter field 'statuss'"}
```

The typo is reported rather than silently returning everything.

## Variations

- **`OR` across relations** cannot use a single index; either forbid it or document the cost and cap the result size.
- **Full-text search** is a different mechanism from filtering — a separate endpoint or a separate parameter, with its own ranking and its own limits.
- **OData and GraphQL** give you a grammar for free and a much larger surface to secure; the allowlist still applies.
- **Cursor pagination** needs the sort to be part of the cursor, or page two disagrees with page one.

## Where this bends

Assumes the filter maps to a column. On a computed value no index serves it and the plan is a scan however the grammar is written. `aip-160`

## Signals you got it wrong

- A `filter` parameter interpolated into a `WHERE` clause.
- An unknown field ignored, so a client's typo silently returns the whole collection.
- Sorting by any column because the ORM accepts it, with no index behind it.
- A default sort with ties, so rows appear on two pages and disappear from a third.
- Sparse fieldsets that can request a field the caller is not authorised to read.
