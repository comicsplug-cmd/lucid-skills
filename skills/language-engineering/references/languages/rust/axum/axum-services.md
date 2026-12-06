> Source: axum and tower documentation; `IntoResponse` and extractor trait docs.
> last-checked: 2026-12-04 · applies-to: axum 0.7+, tower 0.4+

# Axum Services

## Handler shape

```rust
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<User>, ApiError> {
    let user = state.store.find(id).await?;   // ? converts StoreError -> ApiError
    Ok(Json(user))
}
```

- **Extractors run in declaration order.** A body-consuming extractor must be last; anything after it
  gets a "body already consumed" error at runtime, not compile time.
- **Return `Result<_, ApiError>`** and implement `IntoResponse` once for `ApiError`. Do not hand-build
  status codes in every handler.
- **Validate at the boundary** with a typed extractor — a `Json<CreateUser>` where `CreateUser`
  deserialises into validated newtypes. Do not re-validate inside the store.

## Error mapping, once

```rust
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            ApiError::NotFound { .. } => (StatusCode::NOT_FOUND, "not_found"),
            ApiError::Conflict { .. } => (StatusCode::CONFLICT, "conflict"),
            ApiError::Unavailable(_) => (StatusCode::SERVICE_UNAVAILABLE, "unavailable"),
        };
        let body = Json(json!({ "error": { "code": code, "correlation_id": self.id() } }));
        (status, body).into_response()
    }
}
```

The driver message stays server-side; the client gets a stable `code` and a correlation id.

## State

```rust
#[derive(Clone)]
struct AppState {
    pool: PgPool,          // pools are cheap to clone (Arc inside)
    config: Arc<Config>,
}
```

- State must be `Clone`; make it cheap to clone with `Arc` rather than cloning data.
- Never wrap the whole state in a `Mutex` — that serialises every request.
- `FromRef` splits a large state into per-handler substates.

## Middleware order

tower layers compose outside-in on the request and inside-out on the response:

```
tracing -> timeout -> rate limit -> auth -> handler
```

- Tracing outermost, so a timed-out or rejected request is still logged.
- Timeout before rate limiting, so a slow request cannot hold a permit indefinitely.
- Auth after rate limiting, so unauthenticated floods are cheap to reject.
- A layer that needs the authenticated identity must sit after the auth layer.

## Extractor ordering pitfalls

| Symptom | Cause |
|---|---|
| 500 "Body already extracted" | `Json` not last in the argument list |
| 415 on a valid request | Missing `Content-Type: application/json` — axum requires it |
| 422 instead of 400 | `Json` rejection; map it if your contract says 400 |
| Route not matched | Path syntax: `{id}` in 0.8+, `:id` in 0.7 — check the version |

## Testing a handler

Test the router, not the handler function: `Router::new().route(...).oneshot(Request::builder()...)`.
That exercises extractors, middleware, and error mapping together — which is where the bugs are.

## Graceful shutdown

`axum::serve(listener, app).with_graceful_shutdown(signal)` — stop accepting, drain in-flight requests
to a deadline, then close the pool. A `tokio::time::timeout` around the drain prevents a stuck request
from blocking the deploy forever.
