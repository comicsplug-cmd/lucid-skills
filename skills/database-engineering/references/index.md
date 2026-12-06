# Reference Index — Database Engineering

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Migrations | `references/migrations/` | 1 | 800 |
| Schema | `references/schema/` | 1 | 850 |

Total: **~1650 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/migrations/migrations-and-transactions.md` | Expand-contract, rollback, isolation levels, deadlocks, soft delete, retention | Changing a live table or debugging contention | 800 |
| `references/schema/schema-and-indexing.md` | Keys, constraints, normalization trade-offs, index types and selectivity, reading plans, N+1 | Designing a schema or a query is slow | 850 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
