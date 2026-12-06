# API Contracts

## Resources

| Good | Bad | Why |
|---|---|---|
| `GET /invoices` | `GET /getInvoices` | The method already says "get" |
| `POST /invoices` | `POST /invoices/create` | Creation is the POST |
| `GET /invoices/{id}/lines` | `GET /invoiceLines?id=` | Sub-resources express containment |
| `POST /invoices/{id}/void` | `PATCH /invoices/{id}` with `{status:"void"}` | A state transition with rules is an action, not a field edit |

Use plural nouns, lowercase, hyphens for multiword segments. Nest at most two levels; deeper nesting
means the child deserves a top-level resource.

## Status codes

| Code | Meaning | Common misuse |
|---|---|---|
| `200` | Success with a body | Returning an error here |
| `201` | Created; include `Location` | Omitting the new resource's URL |
| `202` | Accepted for async processing | Using it for a synchronous success |
| `204` | Success, no body | Returning `{}` instead |
| `400` | Malformed request (syntax, type) | Using it for business-rule failures |
| `401` | No valid credentials | Using it for "logged in but not allowed" |
| `403` | Authenticated, not permitted | Leaking whether a resource exists |
| `404` | Absent — or hidden from this caller | Using `403` where existence must not leak |
| `409` | Conflict with current state | Using `400` for a duplicate |
| `422` | Well-formed, semantically invalid | Using `400` for a validation rule |
| `429` | Rate limited; send `Retry-After` | Returning `503` |
| `5xx` | Our fault | Returning `500` for a client error |

`404` versus `403`: if revealing existence is itself a leak (another tenant's resource), return `404`.
Otherwise `403` with a message saying who can grant access.

## Error shape

One shape, everywhere:

```json
{
  "error": {
    "code": "invoice_already_paid",
    "message": "This invoice was paid on 2026-11-28 and cannot be voided.",
    "details": [{"field": "status", "issue": "must be 'open'"}],
    "correlation_id": "01J8Z9..."
  }
}
```

- `code` is stable and machine-readable; clients branch on it. Adding a code is a minor change;
  renaming one is breaking.
- `message` is for humans and may change without notice. Clients must not parse it.
- `details` carries field-level validation, for forms.
- `correlation_id` ties the response to logs. Without it a support ticket is unactionable.
- No stack traces, internal paths, SQL, or driver messages (`standards/security-baseline.md` §8).

## Pagination

Prefer **cursor** pagination for anything that changes between requests.

```
GET /invoices?limit=50&cursor=eyJpZCI6MTIzfQ
→ { "items": [...], "next_cursor": "eyJpZCI6MTczfQ" }
```

- Offset pagination skips or duplicates rows when items are inserted or deleted mid-scroll.
- Cursor must encode a stable sort key (id plus timestamp), not a row number.
- Always cap `limit`; default 20–50, maximum 100–200. An uncapped limit is a DoS vector.
- Return an explicit `next_cursor: null` rather than omitting the field.
- Offset is acceptable for small, stable, admin-only datasets where "page 7 of 12" is genuinely
  needed.

## Filtering and sorting

- Whitelist sortable fields. An arbitrary `?sort=` becomes an index-free scan and, worse, an injection
  surface if it reaches SQL (`standards/security-baseline.md` §2).
- Filters are exact-match or explicitly documented; "contains" on a large column needs a trigram or
  full-text index, not `LIKE '%x%'`.
- Unknown query parameters: ignore silently or reject with `400`, but choose once and document it.

## Versioning

| Strategy | Use |
|---|---|
| URL prefix (`/v2/`) | Public APIs with external consumers. Simplest to reason about |
| Header (`Accept: application/vnd.x.v2+json`) | Internal APIs where URLs must stay stable |
| Field-level evolution | Only for additive, backward-compatible changes |

Additive changes (new optional field, new endpoint, new enum value the client tolerates) are not
breaking. Removing a field, tightening validation, changing a type, or changing default behavior is
breaking and needs a version or a migration window with a deprecation date.

## Idempotent creates

```
POST /orders
Idempotency-Key: 4b1f8c2e-...
```

Server behaviour: look up the key. If present, return the stored response verbatim. If absent, process,
store the response with the key (24h TTL is typical), return it. A concurrent duplicate request gets
`409` or waits for the first to complete.

Without this, a client timeout followed by a retry creates two orders, and no amount of client-side
care prevents it — the client genuinely does not know whether the first request landed.
