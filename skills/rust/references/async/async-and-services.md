# Async and Services

## Runtime choice

| Runtime | Use |
|---|---|
| `#[tokio::main]` multi-thread | Services, servers. Default. |
| `current_thread` | Tests, single-threaded CLIs, `wasm` |
| `tokio::test` | Async tests; add `flavor = "multi_thread"` only when the test needs parallelism |

One runtime per process. Two runtimes in one binary is a source of deadlocks that look like random
hangs.

## Cancellation safety

A future is **cancel-safe** if dropping it mid-`.await` leaves no work half-done. This matters
because `select!`, `timeout`, and client disconnects drop futures at arbitrary await points.

| Cancel-safe | Not cancel-safe |
|---|---|
| `mpsc::Receiver::recv` | `AsyncReadExt::read_exact` (partial read is lost) |
| `tokio::time::sleep` | `AsyncWriteExt::write_all` (partial write is lost) |
| `JoinHandle` | A hand-written multi-step state machine without cleanup |
| `Semaphore::acquire` | Anything that mutates shared state before its first await and cannot roll back |

Rules:

- Around a non-cancel-safe future, either buffer into a local and commit at the end, or guard with a
  drop-guard that restores the invariant.
- A `timeout` around a database write that is not idempotent is a data-corruption pattern: the write
  may still land after the timeout fires.
- Document non-cancel-safe usage at the call site. It is invisible in review otherwise.

## Blocking work

```rust
// Wrong: stalls a worker thread for the duration of the hash.
let hash = expensive_hash(&input);

// Right: move it off the async scheduler.
let hash = tokio::task::spawn_blocking(move || expensive_hash(&input)).await??;
```

- CPU-bound work over ~1ms goes to `spawn_blocking`.
- File I/O uses `tokio::fs`, which is `spawn_blocking` underneath but keeps the call site honest.
- A blocking call inside a `current_thread` runtime deadlocks the whole process.
- `std::sync::Mutex` held across an `.await` is a deadlock waiting for a second task; use
  `tokio::sync::Mutex` only when the guard must cross an await, and prefer restructuring so it does
  not.

## Axum handlers

```rust
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<User>, ApiError> {
    let user = state.store.find(id).await?;   // ? converts StoreError -> ApiError
    Ok(Json(user))
}
```

- **Extractors run in declaration order.** `Body`-consuming extractors must be last.
- **Return `Result<_, ApiError>`** and implement `IntoResponse` once for `ApiError`. Do not hand-build
  status codes in every handler.
- **Validate at the boundary** with a typed extractor (`Json<CreateUser>` where `CreateUser`
  deserialises into validated newtypes). Do not re-validate inside the store.
- **State is cheap to clone**: `AppState` holds `Arc`-wrapped pools and config, never a `Mutex` around
  everything.

## Middleware

`tower` layers compose outside-in on the request and inside-out on the response. Order matters:

```
tracing -> timeout -> rate limit -> auth -> handler
```

- Tracing outermost, so a timed-out or rejected request is still logged.
- Timeout before rate limiting, so a slow request cannot hold a permit indefinitely.
- Auth after rate limiting, so unauthenticated floods are cheap to reject.
- A layer that needs the authenticated identity must sit after the auth layer.

## SQLx

- `query!` / `query_as!` for compile-time checking against a live schema or `.sqlx` offline data.
- Pool sizing: start at `max_connections = 2 × cores`, and remember the database's own connection
  limit is shared across every replica.
- Always bind parameters; never format SQL with user input (`standards/security-baseline.md` §2).
- Set `acquire_timeout` — the default wait is long enough to turn a saturated pool into a hung
  service instead of an error.
- Transactions: `pool.begin()` then `tx.commit()`; a dropped `Transaction` rolls back, which is the
  behavior you want on the error path.

## Shutdown

On `SIGTERM`: stop accepting new connections, wait for in-flight requests up to a deadline, close the
pool, then exit. Without this, a rolling deploy drops requests and the error budget pays for it.
`axum::serve(...).with_graceful_shutdown(signal)` plus a `tokio::time::timeout` around the drain.
