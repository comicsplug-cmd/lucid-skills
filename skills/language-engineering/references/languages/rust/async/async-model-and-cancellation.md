> Source: `std::future`, `tokio::select!`, and Tokio's task documentation.
> last-checked: 2026-12-04 · applies-to: Rust 2021 edition; tokio 1.x

# Async Model and Cancellation

## What a future is

A future is a state machine that does nothing until polled. `.await` is a yield point: the task is
suspended and the executor runs something else. Nothing runs in the background unless a task was
spawned.

- **Async is not parallel.** One task runs at a time per worker thread; concurrency comes from many
  tasks interleaving at await points.
- **An unspawned future does no work.** Building a future and dropping it is a no-op — a common bug
  when a helper returns a future that is never awaited.
- **Blocking inside a task blocks the thread**, and therefore every other task scheduled on it.

## Cancellation safety

A future is **cancel-safe** if dropping it mid-`.await` leaves no work half-done. This matters because
`select!`, `timeout`, and client disconnects drop futures at arbitrary await points.

| Cancel-safe | Not cancel-safe |
|---|---|
| `mpsc::Receiver::recv` | `AsyncReadExt::read_exact` — the partial read is lost |
| `tokio::time::sleep` | `AsyncWriteExt::write_all` — the partial write is lost |
| `JoinHandle` | A hand-written multi-step state machine without cleanup |
| `Semaphore::acquire` | Anything mutating shared state before its first await that cannot roll back |

Rules:

- Around a non-cancel-safe future, buffer into a local and commit at the end, or guard with a
  drop-guard that restores the invariant.
- **A `timeout` around a non-idempotent database write is a data-corruption pattern**: the write may
  still land after the timeout fires. Pair it with an idempotency key.
- Document non-cancel-safe usage at the call site. It is invisible in review otherwise.

```rust
// Safe: recv is cancel-safe, so losing the race loses nothing.
tokio::select! {
    Some(msg) = rx.recv() => handle(msg).await,
    _ = tokio::time::sleep(Duration::from_secs(5)) => { /* timeout path */ }
}
```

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
- `std::sync::Mutex` held across an `.await` deadlocks when another task needs the same lock; use
  `tokio::sync::Mutex` only when the guard must cross an await, and prefer restructuring so it does not.

## Structured concurrency

- `tokio::spawn` detaches: the task outlives the scope that started it, and a panic inside it is
  captured in the `JoinHandle`. Do not spawn and discard the handle unless the task is genuinely
  fire-and-forget.
- `JoinSet` gives you a scope: tasks are awaited together and a panic surfaces where you can see it.
- Prefer `join!` for independent futures that finish together, `try_join!` when the first error should
  abort the rest.

## Common async mistakes

| Symptom | Cause |
|---|---|
| Future never completes | Runtime not running, or a blocking call starved the thread |
| Random hangs under load | `std::sync::Mutex` across `.await` |
| Double-processing | `select!` around a non-cancel-safe future |
| Task panics silently | Spawned and the handle dropped |
| `Send` bound error in a spawned task | A non-`Send` value held across an await |
