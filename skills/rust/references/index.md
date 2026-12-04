# Reference Index — Rust Engineering

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Async | `references/async/` | 1 | 850 |
| Ownership | `references/ownership/` | 1 | 800 |

Total: **~1650 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/async/async-and-services.md` | Tokio runtime choices, cancellation safety, Axum handlers and extractors, tower middleware, SQLx pooling, blocking work | Async service work | 850 |
| `references/ownership/ownership-and-errors.md` | Borrow-checker diagnosis, lifetime elision, newtype and typestate patterns, error enum design, conversion traits | Ownership friction or error design | 800 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
