---
type: knowledge
kind: standard
url: https://docs.stripe.com/api/idempotent_requests
---

# Stripe: Idempotent requests

The first response is saved against the key and returned to retries.

<https://docs.stripe.com/api/idempotent_requests>

## Locator

> Stripe saves the status code and body of the first request made with a given idempotency key after endpoint execution begins.
> — Idempotent requests, Stripe Documentation

> Retries with the same key return the saved response, including 500 errors.
> — Idempotent requests, Stripe Documentation

Cited by [Idempotency](../../Idempotency.md).
