# Reference Index — Rust Engineering

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this file is
the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Language: ownership, lifetimes | `language/` | 1 | 560 |
| Language: traits, generics, errors | `language/` | 1 | 520 |
| Async model and cancellation | `async/` | 1 | 430 |
| Tokio runtime | `tokio/` | 1 | 400 |
| Axum services | `axum/` | 1 | 400 |
| SQLx data access | `sqlx/` | 1 | 420 |
| Security: unsafe and FFI | `security/` | 1 | 430 |
| Testing | `testing/` | 1 | 440 |
| Performance | `performance/` | 1 | 430 |

Total: **~4,030 tokens** across 9 file(s) in 8 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `language/ownership-and-borrowing.md` | Borrow diagnosis, lifetimes, typestate, interior mutability, Send/Sync | Borrow-checker friction, API lifetime design | 560 |
| `language/traits-generics-and-errors.md` | Trait design, dispatch choice, error enums by layer, conversions, derives | Error design, abstraction decisions | 520 |
| `async/async-model-and-cancellation.md` | Futures, cancellation safety, blocking work, structured concurrency | `select!` races, timeouts, hangs under load | 430 |
| `tokio/tokio-runtime.md` | Runtime choice, tasks, channels, sync primitives, time, shutdown | Spawning, channels, graceful shutdown | 400 |
| `axum/axum-services.md` | Handlers, extractor order, error mapping, state, middleware order | Building or debugging an HTTP service | 400 |
| `sqlx/sqlx-data-access.md` | Compile-time queries, pooling, transactions, migrations, type mapping | Any database access | 420 |
| `security/unsafe-and-ffi.md` | Safety contracts, UB classes, FFI rules, audit tooling | Reviewing unsafe code, adding FFI, dependency policy | 430 |
| `testing/testing-strategy.md` | Test layout, async tests, builders, property tests, mutation | Choosing what to test and at which level | 440 |
| `performance/performance-and-profiling.md` | criterion, flamegraph, allocation discipline, common wins | A performance claim or a suspected regression | 430 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed — async plus SQLx, say — load two.

## Cross-references

- HTTP contract, idempotency, and observability: the `backend` skill.
- Schema, indexes, and migration sequencing: the `database` skill.
- Test strategy and CI gates: the `testing-qa` skill.
- Threat model and authorization policy: the `cybersecurity` skill.
