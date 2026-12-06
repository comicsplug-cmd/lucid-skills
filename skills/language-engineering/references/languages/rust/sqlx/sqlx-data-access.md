> Source: sqlx README and query macro documentation; PostgreSQL driver notes.
> last-checked: 2026-12-04 · applies-to: sqlx 0.7+, PostgreSQL 14+

# SQLx Data Access

## Compile-time checked queries

```rust
let user = sqlx::query_as!(User, "SELECT id, email FROM users WHERE id = $1", id)
    .fetch_one(&pool)
    .await?;
```

`query!` and `query_as!` verify SQL and result types against a live database at build time. That is the
main reason to choose sqlx over a runtime-checked ORM: a column rename breaks the build instead of
production.

- **Offline mode** for CI: `cargo sqlx prepare` writes `.sqlx/`; commit it. Without it, a build without
  a database fails.
- Re-run `cargo sqlx prepare` after any schema or query change, or CI uses stale metadata.
- `query_as!` with `as "name!"` for non-null columns the driver cannot prove non-null.

## Pooling

```rust
PgPoolOptions::new()
    .max_connections(2 * num_cpus::get() as u32)
    .acquire_timeout(Duration::from_secs(3))
    .connect(&url)
    .await?
```

- **Start at `2 × cores`.** The database's own `max_connections` is shared across every replica, so the
  cluster total is what matters, not the per-process number.
- **Always set `acquire_timeout`.** The default wait is long enough to turn a saturated pool into a hung
  service instead of a fast 503.
- Do not open a pool per request. One pool per process, shared via state.
- `min_connections` keeps warm connections for latency-sensitive services; it also holds server slots
  during idle periods.

## Transactions

```rust
let mut tx = pool.begin().await?;
sqlx::query!("UPDATE accounts SET balance = balance - $1 WHERE id = $2", amount, from)
    .execute(&mut *tx)
    .await?;
tx.commit().await?;
```

- A dropped `Transaction` rolls back — the correct behaviour on the error path, and the reason `?`
  inside a transaction is safe.
- Keep transactions short: no network calls, no user interaction. A slow third-party API inside a
  transaction holds row locks for that API's worst day.
- Under `repeatable read` or `serializable`, the engine may abort; the application must retry the whole
  transaction, not a single statement.

## Migrations

- `sqlx::migrate!()` embeds migrations at compile time and runs them on startup; version them in
  `migrations/`.
- Migrations are forward-only. Write the rollback as a separate, tested script.
- On a live table, follow expand-contract: add nullable → dual-write → backfill in batches → switch
  reads → drop in a later release.

## Type mapping traps

| Rust | Postgres | Trap |
|---|---|---|
| `i32` | `INT4` | Widening to `bigint` breaks the decode |
| `String` | `TEXT` | Fine; `VARCHAR(n)` adds a length check you must handle |
| `chrono::DateTime<Utc>` | `TIMESTAMPTZ` | `NaiveDateTime` maps to `TIMESTAMP` and silently loses the zone |
| `Decimal` | `NUMERIC` | Never use `f64` for money |
| `Option<T>` | nullable | `Option<Option<T>>` distinguishes NULL from absent, rarely needed |
| `serde_json::Value` | `JSONB` | `JSON` (not `JSONB`) cannot be indexed usefully |

## Query hygiene

- Always bind parameters; never format SQL with user input.
- No `SELECT *` in application code — a schema change silently changes the result shape.
- Batch with `WHERE id = ANY($1)` rather than one query per row; that is the N+1 fix.
- Log slow queries with their parameters redacted, and the plan for anything over the budget.
