---
id: errors
component: errors
domain: backend
summary: One error shape across the API, machine-readable and traceable.
load_when: Defining an error response, or reviewing inconsistent error bodies — "the error message is useless".
bends_when: the failure is on a nested field — a flat error shape loses the path and the client cannot highlight the input
sources: [rfc9457, rfc9110, husseinnasser]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A client can only branch on what is stable.** Prose is rewritten for humans, so a client that parses it breaks on the next copy edit. → Give each problem class a URI `type` and keep `title` identical for every occurrence.

**The status line is read by parties that never see the body.** Proxies, caches and generic clients decide from the code alone. → Repeat the status in the body for consumers that only see the body, and keep the two in agreement.

**An error at depth needs a path, not a message.** "Invalid value" cannot tell a form which of fifty nested inputs to highlight. → Carry a pointer to the failing field beside the human prose.

**Diagnosis needs a ticket number, not a stack trace.** The support engineer has the request, not the process memory, and the caller should not receive internals. → Put a trace id in the body and keep internals in the logs.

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
  "detail": "Invoice inv_8f2c was paid on 2026-11-28.",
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

## Where this bends

Assumes a flat failure. On a nested field the shape loses the path and the client cannot highlight the input. `rfc9457`

## Signals you got it wrong

- Clients parsing `detail` — it is per-occurrence prose. Give them `type` or a `code` to branch on.
- The same `type` returning different `title` values — the pair is meant to be stable.
- Stack traces, SQL or file paths in `detail` — an information leak; see `standards/security.md`.
- An error wrapped in a `200` — see `status-codes`.
