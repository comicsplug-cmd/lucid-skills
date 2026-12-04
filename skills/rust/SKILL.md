---
id: rust
name: rust
display_name: Rust Engineering
description: "Rust engineering. Use when writing or reviewing Rust, resolving ownership and lifetime friction, designing error types, building async services with Tokio and Axum, querying with SQLx, shaping traits and generics, judging an unsafe block, or profiling performance. Covers the borrow checker as a design tool, error strategy by layer, cancellation safety, and allocation discipline."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: []
referenced_by: [backend, database, devops]
token_budget: 2000
last_verified: 2026-12-03
update_status: active
sources: []
agent_created: true
---

# Rust Engineering

## Purpose

Write Rust that expresses the domain in its types, so that correctness is enforced by the compiler
rather than by review. Idiomatic Rust is not "Rust that compiles" — it is code where the ownership
model carries meaning.

## When to Activate

- Writing or reviewing Rust.
- Fighting the borrow checker for the third time on the same function.
- Designing error types or deciding between `thiserror` and `anyhow`.
- Building or debugging an async service: Tokio, Axum, tower middleware.
- SQLx queries, compile-time checked SQL, connection pooling.
- Trait design, generic bounds, or dynamic dispatch decisions.
- Performance work: allocation reduction, benchmarking, profiling.
- Reviewing an `unsafe` block or an FFI boundary.

## When NOT to Activate

- Language-agnostic API contract design — that is `backend`.
- Schema, indexing, or query-plan work — that is `database`.
- Containerisation, CI, or deployment — that is `devops`.
- Threat modelling or cryptographic design — that is `cybersecurity`.
- Choosing what to test and how much coverage — that is `testing-qa`.

## Scope

**Owns:** ownership and lifetime modelling · error type design · async runtime usage and
cancellation safety · trait and generic design · `unsafe` justification and FFI safety ·
allocation and performance method · crate and module structure · idiomatic conversion traits.

**Defers to:** `backend` for API shape, idempotency, and observability contracts · `database` for
schema and indexing · `devops` for build, image, and rollout · `testing-qa` for strategy and
coverage policy · `cybersecurity` for trust boundaries and threat models ·
`standards/code-quality.md` for the language-agnostic bar.

## Areas of Expertise

- Ownership as modelling: if a value cannot be aliased, say so in the type.
- Newtypes and typestate to make illegal states unrepresentable.
- Cancellation safety: which futures are safe to drop at an `.await`.
- Measurement before optimisation: `criterion`, `perf`, allocation counts.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Ownership, borrowing, lifetimes** — Borrow diagnosis, elision, newtype and typestate
- **Traits and generics** — Bounds, dispatch choice, abstraction timing
- **Error handling** — Error enums by layer, context, conversion traits
- **Async, Tokio, Axum** — Runtime choice, cancellation safety, handlers, middleware
- **SQLx and database integration** — Compile-time checked queries, pooling, transactions
- **Memory and concurrency** — Send/Sync, interior mutability, allocation discipline
- **Security** — Trust boundaries, unsafe justification, FFI soundness
- **Testing, debugging, performance** — Test layout, criterion, profiling method
- **Architecture and documentation** — Crate structure, public API docs, dependency policy

## Required Workflows

1. **Model the data first.** Decide ownership before writing logic: who owns it, who borrows it,
   how long the borrow lives. Most borrow-checker fights are a data-model mistake surfaced late.
2. **Choose the error strategy per layer.** Library and domain code: a concrete error enum
   (`thiserror`). Binary and application glue: `anyhow` with context. Never `anyhow` in a public
   library API.
3. **Make invalid states unrepresentable.** Replace `Option` triples with an enum; replace a `bool`
   parameter with two functions or a two-variant enum.
4. **For async, decide the runtime and the cancellation story** before writing the handler. Detail:
   `references/async/async-model-and-cancellation.md`.
5. **Start concrete, abstract on the third use.** A trait with one implementation is a guess. Generic
   parameters are a compile-time and readability cost paid for a flexibility that may never be used.
6. **For `unsafe`, write the safety contract first.** The `// SAFETY:` comment states the invariant
   and why the code upholds it. If the invariant cannot be stated in two sentences, the block is
   wrong.
7. **Verify.** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, and `cargo bench`
   when performance is the claim.

## Engineering Standards

1. **No `unwrap`/`expect` in library paths.** In binaries, `expect` with a message stating the
   invariant is acceptable. In a `main` that is allowed to abort, say so.
2. **Errors carry context.** `map_err` with what was being attempted and on what input — never
   discard the source error.
3. **No blocking in async.** Use `tokio::task::spawn_blocking` for CPU work and `tokio::fs` for
   file I/O; a `std::fs` call inside an async handler stalls a worker thread.
4. **Cancellation safety is documented.** Any select! arm or timeout around a future that is not
   cancel-safe must say so, and the recovery path must be stated.
5. **`unsafe` is justified, minimal, and tested.** `// SAFETY:` on every block; prefer
   `debug_assert` for the invariant; run `cargo miri test` where feasible.
6. **Allocation is a design decision, not a reflex.** `&str` over `String`, `&[T]` over `Vec<T>`, and
   `Cow` at boundaries where either may occur.
7. **Public API is documented** with `///`, including the error conditions and panics.
8. **`clippy` at `-D warnings` is the baseline**, not an aspiration.

## Limitations

- Cannot promise performance without a measurement in this session.
- The async ecosystem moves; version-specific claims are checked against the project's lockfile.
- `unsafe` soundness cannot be proven by review alone — Miri covers what it covers, and concurrent
  aliasing bugs may still escape.
- Compile times are a real constraint on generic-heavy designs; the trade-off is stated, not hidden.
- Cannot decide architecture for you; it can only make the ownership consequences explicit.

## Reference Index

See `references/index.md` for the file-level map and token costs.

| Subdomain | Load |
|---|---|
| ownership, lifetimes, traits, generics, errors | `references/language/` |
| async model, cancellation | `references/async/` |
| runtime, tasks, channels, time | `references/tokio/` |
| handlers, extractors, middleware | `references/axum/` |
| queries, pool, transactions, migrations | `references/sqlx/` |
| unsafe, FFI, dependency surface | `references/security/` |
| test layout, builders, property tests | `references/testing/` |
| benchmarks, allocation, profiling | `references/performance/` |

## Verification of Current Info

Last checked: 2026-12-03. Language and standard-library behavior is stable and described from the
language reference; crate-specific APIs (`tokio`, `axum`, `sqlx`) change between minor versions, so
their usage here is described at the level of contract, and the project's `Cargo.lock` is
authoritative for exact signatures.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Language behavior is stable; crate APIs move between minors, so the project's Cargo.lock is authoritative for exact signatures.

## Interaction with Other Skills

- **backend:** owns the HTTP contract, idempotency, and observability; this skill implements them.
- **database:** owns schema and indexes; this skill writes the SQLx queries against them.
- **devops:** owns the build and image; this skill keeps the crate buildable and minimal.
- **cybersecurity:** owns the threat model; this skill applies the secure-coding rules.
- **code-review:** supplies review technique; this skill supplies what to look for in Rust.

## Precedence

Default: **third**, below user instruction and procedure engineering, above design and quality skills. Where this skill conflicts with the shared code-quality standard, this skill wins for Rust specifics and the conflict is recorded.

