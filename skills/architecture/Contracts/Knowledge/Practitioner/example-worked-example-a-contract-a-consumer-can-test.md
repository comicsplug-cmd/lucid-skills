---
type: knowledge
kind: example
url: https://martinfowler.com/bliki/
---

# Worked example: a contract a consumer can test

```
# The provider publishes behaviour, not just a schema:
GET /orders/{id}
  200 Order              # id, total_cents, currency
  404 problem+json       # not found OR not yours: same shape
  timeout 2s
  retries 0 (idempotent GET only)
  overload 429 + Retry-After

# The consumer tests against the provider in CI, not against a mock:
with provider_running():
    response = get("/orders/123")
    assert response.status in (200, 404)
    assert response.body["currency"] in {"EUR", "USD"}

# Classify every change before publishing:
#   add optional field      compatible
#   add enum value          compatible for tolerant readers
#   remove/rename/retype    breaking -> deprecate with a date and a signal
```

<https://martinfowler.com/bliki/>

Cited by [Contracts](../../Contracts.md).
