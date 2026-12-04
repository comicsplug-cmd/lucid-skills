> Source: Tokio runtime, task, sync, and time module documentation.
> last-checked: 2026-12-04 · applies-to: tokio 1.x

# Tokio Runtime

## Runtime choice

| Runtime | Use |
|---|---|
| `#[tokio::main]` multi-thread | Services and servers. The default |
| `current_thread` | Tests, single-threaded CLIs, `wasm` |
| `#[tokio::test]` | Async tests; add `flavor = "multi_thread"` only when the test needs real parallelism |

One runtime per process. Two runtimes in one binary produces deadlocks that look like random hangs.

## Tasks

```rust
let handle = tokio::spawn(async move { work().await });
// ... later
let result = handle.await?;   // JoinError if the task panicked or was cancelled
```

- `spawn` requires `Send + 'static`: the future cannot borrow from the caller's stack.
- A panic inside a spawned task is captured in `JoinError`, not propagated — log it or the failure is
  invisible.
- `spawn_blocking` for CPU work and blocking I/O; it has its own thread pool (`max_blocking_threads`,
  default 512). Saturating it stalls every blocking call in the process.
- `block_in_place` is only valid on the multi-thread runtime and only when you cannot use
  `spawn_blocking`.

## Channels

| Channel | Use |
|---|---|
| `mpsc` | Many producers, one consumer. The workhorse |
| `oneshot` | One value, one time — a response channel |
| `broadcast` | Many consumers, every message, lagging receivers drop |
| `watch` | Latest value only — config and shutdown signals |

- Bound `mpsc` queues. An unbounded queue turns overload into memory exhaustion and a much longer
  outage; a full bounded queue gives you backpressure.
- `broadcast` receivers lag and return `RecvError::Lagged`; handle it rather than panicking.

## Synchronisation

| Primitive | Use | Note |
|---|---|---|
| `tokio::sync::Mutex` | Guard must cross `.await` | Slower than `std::sync::Mutex` |
| `std::sync::Mutex` | Guard never crosses `.await` | Preferred; cheaper |
| `RwLock` | Read-heavy | Writers can starve |
| `Semaphore` | Bounded concurrency | The cleanest way to cap in-flight work |
| `Notify` | Wake one or all waiters | No stored value |
| `OnceCell` | Lazy init | Prefer `std::sync::OnceLock` for non-async init |

## Time

- `sleep` for delays; `interval` for periodic work. `interval`'s first tick fires immediately — call
  `interval.tick().await` once before the loop if that is not wanted.
- `timeout(dur, fut)` returns `Err(Elapsed)`. The inner future is dropped, so see cancellation safety.
- Tokio's clock is mockable with `tokio::time::pause()` in tests — the only reliable way to test
  timeouts without sleeping for real.

## Graceful shutdown

```rust
let (tx, mut rx) = tokio::sync::watch::channel(false);
axum::serve(listener, app)
    .with_graceful_shutdown(async move {
        let _ = rx.changed().await;
    })
    .await?;
```

On `SIGTERM`: stop accepting, drain in-flight requests up to a deadline, close the pool, exit. Without
this, a rolling deploy drops requests and the error budget pays for it.

## Runtime configuration worth setting

- `max_blocking_threads` — raise only if blocking work genuinely exceeds the default pool.
- `worker_threads` — leave at core count unless you have measured otherwise.
- `thread_keep_alive` — matters for bursty services that idle.
- Enable `tokio::task::Builder` names in development so a stuck task is identifiable in a dump.
