---
id: pagination
component: pagination
domain: backend
summary: Bound every collection, with a token the client cannot parse.
load_when: An endpoint returns a list that can grow — "the list loads forever".
bends_when: the sort key is not unique — cursors then skip or repeat rows silently
sources: [aip-158, rfc9110, husseinnasser, fowler-bliki]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

Every collection is paginated from the first release, with a documented default page size, a hard
maximum, and an opaque token for the next page.

## How to

1. Add pagination **up front**. AIP-158 treats adding it later as backwards-incompatible: a client
   receiving all 75 items starts receiving 50, with no code to advance.
2. Request: `page_size` (optional) and `page_token` (optional).
3. Response: the items and `next_page_token`. An empty token is the **only** end-of-collection signal.
4. Choose a default (50 in AIP-158) and a maximum (1000). A `page_size` above the maximum is coerced
   down, not rejected.
5. Make the token **opaque and URL-safe**. Base64 of a readable cursor is not opacity — clients decode
   it, and the encoding becomes part of your contract.
6. Scope the token to the query. Changing the filter between pages is an error, not a silent reshuffle.

## Worked example

```
GET /v1/invoices?page_size=50
→ {"invoices": [...], "next_page_token": "Cg0IARDK..."}

GET /v1/invoices?page_size=50&page_token=Cg0IARDK...
→ {"invoices": [...], "next_page_token": ""}   // end
```

## Variations

- **Offset pagination** for small, stable, admin-only sets where "page 7 of 12" is genuinely needed. It
  skips or duplicates rows when items are inserted mid-scroll, which is why it suits feeds poorly.
- **Keyset pagination** (`WHERE (created_at, id) < ($ts, $id)`) when the token must survive a database
  restore or a deploy. It is the mechanism behind most opaque tokens.
- **`total_size`** is optional in AIP-158 and may be an estimate. Label it as such or omit it; an exact
  count over a large collection is a second query you did not budget for.
- **Expiring tokens**: AIP-158 suggests about three days when tokens are stored. Expiry is invisible
  until it fires, so document the window.

## Where this bends

Assumes a total order. Without one — `ORDER BY created_at` with ties — the cursor lands mid-run and page two
drops rows that page one showed. Add `id` to both the sort and the token. `aip-158`

## Signals you got it wrong

- A response with no `next_page_token` key rather than an empty one — clients cannot tell "end" from
  "field missing".
- A token that decodes to `{"offset": 50}` — the client is now coupled to your storage layout.
- Negative `page_size` accepted — AIP-158 specifies an `INVALID_ARGUMENT` error.
- An endpoint that returns everything when `page_size` is omitted — the default is a cap, not a bypass.
- Page 2 missing rows that page 1 also returned — offset drift, or a token that does not encode a
  stable sort key.
