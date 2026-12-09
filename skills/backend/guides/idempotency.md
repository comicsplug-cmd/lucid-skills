---
id: idempotency
component: idempotency
domain: backend
summary: Make a creating request safe to retry without duplicate side effects.
load_when: A POST or PATCH can be retried by a client, proxy, or queue — "it charged my customer twice".
bends_when: the key is stored per process — a retry to another instance is a second charge
sources: [idem-draft, rfc9457, stripe-idem, bytebytego, husseinnasser]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A retry cannot tell whether the first attempt landed.** The response was lost, not necessarily the request, and the client has no way to distinguish the two. → Make the key the identity of the request so a repeat resolves to the original result.

**The key store is shared or the guarantee is not one.** A key in process memory is invisible to the instance that receives the retry. → Put keys in storage all instances reach and make the write atomic.

**A key reused with a different body is a client bug, not a new request.** Returning the first response hides a corrupted caller; treating it as new defeats the key. → Store a fingerprint of the payload and reject a mismatch.

**The response is part of the idempotency record.** A retry that arrives before the first has finished is a duplicate execution in progress. → Store the status and body after completion and return 409 while it is in flight.

## What good looks like

A retried request returns the first response, unchanged, and creates nothing new. The client can retry
after a timeout without knowing whether the first attempt landed.

## How to

1. The client generates the key and sends it as a **structured field with a String value**:

   ```
   Idempotency-Key: "8e03978e-40d5-43e8-bc93-6894a57f9324"
   ```

   The quotes are syntax; an unquoted UUID does not parse as a structured String field.
2. The server records `(client identity, key)` and, when bodies can differ, a **fingerprint**: a digest
   of the payload stored beside the key.
3. First request: process, store status + body + fingerprint, return.
4. Retry, original completed: return the stored status and body verbatim.
5. Retry, original in flight: `409 Conflict`.
6. Same key, different payload: `422`, on fingerprint mismatch.

## Worked example

```
POST /v1/orders
Idempotency-Key: "4b1f8c2e-9d31-4a7f-8c02-1e5b6d7a9c33"
Content-Type: application/json

{"sku":"A-1180","qty":2}

201 Created
{"id":"ord_8f2c","status":"open"}
```

Same key and body again: `201`, identical body. Same key with `"qty":3`: `422`.

## Variations

- **Natural unique constraint** (`orders.reference`): the database is the lock. Skip the dedupe store and
  let the unique violation become `409` — cheaper, but needs a client-supplied stable identifier.
- **At-least-once queue consumer**: the key is the message id. Set the TTL to the maximum redelivery
  window, or the store expires while the broker retries.
- **Scoping**: look keys up by client identity plus key. A globally unique key space lets a guessed key
  read another client's response.
- **Missing header on a documented idempotent operation**: the draft specifies `400`.
- **Not applicable**: `PUT` and `DELETE` are already idempotent by method semantics (RFC 9110 §9.2.2);
  keys cost storage and buy nothing.
- **TTL**: 24 hours is common; the draft leaves expiry to the resource.

## Where this bends

Assumes the key store is shared. Stored per process, a retry to another instance charges twice. `stripe-idem`

## Signals you got it wrong

- Two orders after a client timeout — no dedupe store, or the key is not scoped per client.
- A retry returns `409` for a request that already succeeded — the key was stored before the response;
  store it after.
- Clients reusing one key for different payloads and getting the first response back — no fingerprint
  was stored.

## Status of the specification

`Idempotency-Key` is **not yet an RFC**. `draft-ietf-httpapi-idempotency-key-header-09` (21 Nov 2026)
declares intended Standards Track; the datatracker lists it as a working document. Call it a draft.
