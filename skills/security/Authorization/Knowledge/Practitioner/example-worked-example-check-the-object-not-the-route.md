---
type: knowledge
kind: example
url: https://cheatsheetseries.owasp.org/
---

# Worked example: check the object, not the route

```python
# Route middleware says "signed in". It does not say "may see this".
@app.get("/invoices/{invoice_id}")
def get_invoice(invoice_id, user):
    # push the scope into the query, not a loop over the results
    row = db.one("SELECT * FROM invoices WHERE id = ? AND org_id = ?",
                 invoice_id, user.org_id)
    if row is None:
        raise NotFound()      # same shape for missing and forbidden
    return row

# One policy function, called by every route:
def can(user, action, obj) -> bool: ...
```

An id in the URL is a claim by the caller. Check the caller's relationship to
the object, server-side, on every request. A list endpoint that checks per
item turns one decision into N queries; scope the query instead.

<https://cheatsheetseries.owasp.org/>

Cited by [Authorization](../../Authorization.md).
