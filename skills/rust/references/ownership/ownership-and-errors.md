# Ownership and Errors

## Diagnosing borrow-checker friction

The compiler is usually right, and the error is usually a data-model problem. Four questions, in
order:

1. **Who actually owns this value?** If two places both need to mutate it, one of them should not.
2. **How long does the borrow really need to live?** Often shorter than written — scope the borrow
   down to the statement that needs it.
3. **Is this a shared-read or a mutate case?** Shared reads want `&T`; mutation wants `&mut T` or
   interior mutability (`RefCell`, `Mutex`, `RwLock`) with a stated reason.
4. **Am I fighting the borrow checker to model a graph?** Then the answer is indices (`Vec` + `usize`
   ids), `Rc<RefCell<_>>`, or an arena — not more `&`.

### Common shapes and their real fixes

| Symptom | Usual cause | Fix |
|---|---|---|
| "cannot borrow as mutable more than once" | Two mutable borrows overlap in time | Shorten the first borrow's scope; split the struct |
| "does not live long enough" | Returning a reference to a local | Return the owned value, or take the buffer as `&mut` out-param |
| "cannot move out of borrowed content" | Trying to consume through `&` | `Clone` deliberately, or change the signature to take ownership |
| Lifetime error inside a closure | Closure captures a borrow it outlives | `move` the capture, or restructure so the closure is shorter-lived |
| Self-referential struct | Trying to store a value and a borrow of it | Store an index, or use `ouroboros`/`self_cell` with a stated reason |

## Lifetimes

- **Elision covers most cases.** One input reference → output gets that lifetime. `&self` methods →
  output gets `&self`. If you are writing lifetimes on every function, the API is over-borrowed.
- **Prefer owned or `Cow` at API boundaries** where the caller's lifetime is not obvious.
- **A named lifetime is documentation.** `fn parse<'a>(input: &'a str) -> Token<'a>` says the token
  borrows the input, which is a meaningful contract.

## Making illegal states unrepresentable

```rust
// Weak: two Options that must agree.
struct Connection { host: Option<String>, socket: Option<PathBuf> }

// Strong: the enum states the two possibilities and nothing else.
enum Endpoint { Tcp { host: String, port: u16 }, Unix { path: PathBuf } }
```

Typestate for protocols and builders:

```rust
struct Draft;
struct Published;

struct Article<State> { body: String, _state: PhantomData<State> }

impl Article<Draft> {
    fn publish(self) -> Article<Published> { /* ... */ }
}
impl Article<Published> {
    fn url(&self) -> String { /* only available after publishing */ }
}
```

Newtype for units and identities — the compiler then refuses to mix seconds with milliseconds, or
one entity's id with another's:

```rust
struct UserId(u64);
struct OrderId(u64);
```

## Error design by layer

| Layer | Strategy | Why |
|---|---|---|
| Domain / library | Concrete `enum` via `thiserror` | Callers can match; the set of failures is part of the contract |
| Application / binary | `anyhow::Result` with `.context()` | Callers only log or abort; the chain matters more than the type |
| Boundary (HTTP, CLI) | Map domain error → status/exit code in one place | Keeps transport concerns out of the domain |

```rust
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("record {id} not found")]
    NotFound { id: u64 },
    #[error("conflict on key {key}")]
    Conflict { key: String },
    #[error("database unavailable")]
    Unavailable(#[source] sqlx::Error),
}
```

Rules:

- **`#[source]` preserves the chain.** Without it, the root cause disappears from logs.
- **One `From` impl per source error**, so `?` works without `map_err` noise.
- **Do not expose internal errors across the boundary.** Map `Unavailable(sqlx::Error)` to a 503 with
  a correlation id; the driver message stays server-side (`standards/security-baseline.md` §8).
- **`unwrap` on a `Result` in a library is a panic in someone else's process.**

## Conversions

Implement `From`, get `TryFrom` and `Into` behavior for free where it applies. Prefer a fallible
`TryFrom` for parsing user input, and reserve `From` for conversions that cannot fail — a `From` that
silently substitutes a default is a bug generator.
