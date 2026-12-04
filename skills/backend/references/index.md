# Reference Index — Backend Engineering

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Api | `references/api/` | 1 | 800 |
| Reliability | `references/reliability/` | 1 | 850 |

Total: **~1650 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/api/api-contracts.md` | Resource modelling, status codes, error shape, pagination, filtering, versioning | Designing or reviewing an endpoint | 800 |
| `references/reliability/reliability-and-delivery.md` | Idempotency, queues, outbox, timeouts, retries, circuit breaking, observability | Writes, async work, or failure handling | 850 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
