---
type: knowledge
kind: standard
url: https://www.postgresql.org/docs/current/transaction-iso.html
---

# PostgreSQL: Serializable Isolation and Serialization Failures

Serialization failures are expected; the application must retry.

<https://www.postgresql.org/docs/current/transaction-iso.html>

## Locator

> Applications using this level must be prepared to retry transactions due to serialization failures.
> — PostgreSQL 13.2: Serializable Isolation

Cited by [Transactions](../../Transactions.md).
