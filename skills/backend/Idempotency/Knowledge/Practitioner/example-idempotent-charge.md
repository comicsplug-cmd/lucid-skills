---
type: knowledge
kind: example
url: https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/
---

# Worked example: a charge that survives a retry

A client sends `POST /charges` with `Idempotency-Key: 0f8c…` and a JSON body. The
network drops the response, so the client retries with the same key and the
same body.

The server does, in one transaction:

1. `INSERT INTO idem (key, fingerprint, state) VALUES (?, ?, 'in_flight')` with a
   unique constraint on `key`. A conflict means another attempt owns the key.
2. If the stored `fingerprint` differs from `sha256(body)`, answer `422`: the
   key was reused with a different payload, which is a client bug.
3. If the row is `in_flight`, answer `409` with `Retry-After`.
4. If the row is `done`, return the stored status and body unchanged.
5. Otherwise do the work, then store the status and body and set `done` in the
   same transaction as the charge.

```sql
CREATE TABLE idem (
  key         TEXT PRIMARY KEY,
  fingerprint TEXT NOT NULL,
  state       TEXT NOT NULL CHECK (state IN ('in_flight', 'done')),
  status      INTEGER,
  body        TEXT,
  created_at  TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

The unique primary key is what makes step 1 atomic: two instances racing on the
same key produce one insert and one conflict, not two charges. An in-memory map
passes a single-process test and fails the moment a retry lands on another
instance.

The header is an IETF draft, not a finalized RFC, so the name and semantics are
still the vendor's to define; check what the API you call actually documents.

<https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/>

Cited by [Idempotency](../../Idempotency.md).
