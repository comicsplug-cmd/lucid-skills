---
id: errors
component: errors
domain: backend
summary: One error shape across the API, machine-readable and traceable.
load_when: Defining an error response, or reviewing inconsistent error bodies — "the error message is useless".
sources: [rfc9457, rfc9110]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

Every failure returns `application/problem+json` with a stable `type`, a `title`, the `status`, and a
`detail` for humans. A client branches on `type`; a support engineer finds the request by its trace id.

## How to

RFC 9457 defines five members. Use them, and add extensions rather than inventing a parallel shape.

```json
{
  "type": "https://api.example.com/problems/invoice-already-paid",
  "title": "Invoice already paid",
  "status": 409,
  "detail": "Invoice inv_8f2c was paid on 2026-11-28 and cannot be voided.",
  "instance": "/v1/invoices/inv_8f2c/void",
  "trace_id": "01J8Z9K3..."
}
```

1. `type` is a URI identifying the problem class. Make it dereferenceable to documentation.
2. `title` is short, stable, and identical for every occurrence of that `type`.
3. `status` repeats the HTTP status, for consumers that see only the body.
4. `detail` is per-occurrence and human-facing. It may change without notice.
5. `instance` identifies this occurrence.
6. Extensions are allowed. `trace_id` and a field-level `errors[]` are the two worth adding.

## Worked example

Validation failure with field detail:

```json
{
  "type": "https://api.example.com/problems/validation",
  "title": "Request validation failed",
  "status": 422,
  "detail": "2 fields failed validation.",
  "errors": [
    {"field": "email", "code": "invalid_format", "detail": "Missing @."},
    {"field": "qty", "code": "out_of_range", "detail": "Must be 1-99."}
  ]
}
```

## Variations

- **`type: "about:blank"`** when the status code is the whole story (RFC 9457 §4.2.1); `title` then
  carries the meaning. Suits `500`, where detail would leak internals.
- **Existing envelope** (`{error: {code, message}}`): keep it, and add `type` and `status` inside. A
  wholesale shape change breaks every client at once for a cosmetic gain.
- **gRPC**: the same information lives in `google.rpc.Status` with details. Pick a shape per transport
  rather than translating on every call.
- **Not applicable**: `204` and `3xx` responses carry no problem body.

## Signals you got it wrong

- Clients parsing `detail` — it is per-occurrence prose. Give them `type` or a field `code` to branch on.
- The same `type` returning different `title` values — the pair is meant to be stable.
- Stack traces, SQL, or file paths in `detail` — an information leak; `standards/security.md` §4.
- An error wrapped in a `200` — see `status-codes`.
- A different error shape per endpoint — every client writes a second parser.
