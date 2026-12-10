---
type: knowledge
kind: example
url: https://martinfowler.com/bliki/
---

# Worked example: keyset pagination with a tie-breaker

```sql
-- The order must be unique or the cursor is not a position.
SELECT id, created_at, total_cents
FROM orders
WHERE (created_at, id) < (:last_created_at, :last_id)   -- seek, not OFFSET
ORDER BY created_at DESC, id DESC
LIMIT :n;
```

```
cursor = base64(json({"created_at": last.created_at, "id": last.id}))
# opaque to the client: the encoding may change, the meaning may not
# end of collection: return an explicit empty token, not a null page
```

<https://martinfowler.com/bliki/>

Cited by [Pagination](../../Pagination.md).
