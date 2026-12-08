---
id: status-codes
component: status-codes
domain: backend
summary: Choose the status code that answers the client's next question.
load_when: Deciding which code an endpoint returns, or reviewing a handler that picks one — "should this be a 400 or a 404".
bends_when: the failure is partial — one code cannot describe a batch where half succeeded
sources: [rfc9110, aip-193, husseinnasser]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

The code alone tells the client what happened and whether retrying could help. A client that reads only
the status line still behaves correctly.

## How to

Start from the question the client asks, then pick the code that answers it.

| Client's question | Code | Meaning |
|---|---|---|
| Did it work? | `200` / `201` / `204` | Body; created + `Location`; no body |
| Is it still running? | `202` | Accepted; completion is out of band |
| Is my request malformed? | `400` | Syntax, type, or a missing required header |
| Am I authenticated? | `401` | No valid credentials; include `WWW-Authenticate` |
| Am I allowed? | `403` | Authenticated, not permitted |
| Does it exist? | `404` | Absent — or hidden from this caller |
| Does it conflict with state? | `409` | Version, uniqueness, in-flight duplicate |
| Well-formed but invalid? | `422` | A business or validation rule failed |
| Should I slow down? | `429` | Include `Retry-After` |
| Is it your fault? | `5xx` | `500` unexpected, `503` unavailable |

## Worked example

Creating a user whose email is taken returns `409 Conflict`, not `400`. The request is well-formed;
the *state* conflicts. The client's remedy differs: a `400` says "fix your syntax", a `409` says "this
exists, sign in instead".

## Variations

- **`404` instead of `403`** when revealing existence is itself a leak, such as another tenant's
  resource. The code becomes a privacy control rather than an accuracy one.
- **`400` for both malformed and invalid** when the distinction is not worth maintaining. Many APIs do
  this and put the detail in the body. Choose once and document it.
- **`202` for slow writes** when the client cannot wait — paired with a status resource it can poll, or
  the client has no way to learn the outcome.
- **`409` with `If-Match`** for optimistic concurrency, which is the mechanism RFC 9110 §13.1.1 defines.
- **`410 Gone`** for a resource that existed and was deliberately removed, which reads differently to a
  client than `404`.

## Where this bends

Assumes one outcome. A batch where half succeeded has no single code, and a 200 with a per-item list is the honest answer. `aip-193`

## Signals you got it wrong

- `200` with `{"success": false}` — proxies, caches, and generic client libraries act on the status
  line and will treat this as success.
- `500` for a validation failure — a client error that pages the wrong person.
- `401` when the caller is authenticated but lacks a role — the client retries the same credentials
  indefinitely.
- `403` where existence should stay hidden — the caller learns the resource is there.
- `400` for a duplicate — the client cannot tell "fix your request" from "this already exists".
