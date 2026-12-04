> Source: The Rust Programming Language ch. 10 and 17; `std::error` documentation.
> last-checked: 2026-12-04 · applies-to: Rust 2021 edition, 1.75+

# Traits, Generics, and Errors

## Traits: start concrete, abstract on the third use

A trait with one implementation is a guess. Generic parameters cost compile time and readability for
flexibility that may never be used.

- **Third use is the signal.** Two implementations is a coincidence; three is a pattern.
- **Prefer generics for zero-cost and `dyn` for compile-time and binary size.** `impl Trait` in argument
  position is the ergonomic form of a generic.
- **Object safety**: a trait is `dyn`-compatible only if it has no generic methods, no `Self` returns,
  and no associated constants. If you need `dyn`, design for it from the start.
- **Sealed traits** (`pub trait X: private::Sealed`) let you add methods later without breaking
  downstream implementors.

```rust
// Extension point that stays evolvable.
mod private { pub trait Sealed {} }

pub trait Store: private::Sealed {
    fn get(&self, id: u64) -> Option<&Record>;
}
```

### Dispatch choice

| | Generic (`impl T`) | `dyn Trait` |
|---|---|---|
| Dispatch | Static, inlinable | Vtable lookup |
| Binary size | Larger (monomorphised per type) | Smaller |
| Heterogeneous collections | Impossible | Natural |
| Compile time | Higher | Lower |

Default to generics; switch to `dyn` when you need a `Vec<Box<dyn Trait>>` or when monomorphisation
bloats the binary.

## Error design by layer

| Layer | Strategy | Why |
|---|---|---|
| Domain / library | Concrete `enum` via `thiserror` | Callers can match; the failure set is part of the contract |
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

- **`#[source]` preserves the chain.** Without it the root cause vanishes from logs.
- **One `From` impl per source error**, so `?` works without `map_err` noise everywhere.
- **Do not leak internals across the boundary.** Map `Unavailable(sqlx::Error)` to a 503 with a
  correlation id; the driver message stays server-side.
- **`unwrap` on a `Result` in a library is a panic in someone else's process.** In binaries, `expect`
  with a message stating the invariant is acceptable.

## Conversions

Implement `From` and get `Into` for free. Use `TryFrom` for anything that can fail — parsing user
input, narrowing integers, validating identifiers.

A `From` impl that silently substitutes a default is a bug generator: it makes a lossy conversion look
infallible. If data can be lost or rejected, it is `TryFrom`.

## Derives worth knowing

| Derive | Watch for |
|---|---|
| `Debug` | Required for `unwrap`/`expect`; derive it everywhere |
| `Clone` | Cheap for `Arc`, expensive for `Vec` — cloning in a hot loop is a silent cost |
| `PartialEq` / `Eq` | `Eq` needs total ordering; floats are only `PartialEq` |
| `Hash` | Must agree with `Eq`, or map lookups fail mysteriously |
| `Default` | `Default` on a struct with a required field hides a missing value |
| `Serialize` / `Deserialize` | Add `#[serde(deny_unknown_fields)]` at trust boundaries |

## Closures and `Fn` traits

- `Fn` — callable by shared reference; `FnMut` — needs `&mut`; `FnOnce` — consumes captured values.
- A closure capturing by move is `FnOnce` unless everything captured is `Copy` or borrowed.
- `impl Fn(&T) -> bool` in argument position is usually better than a boxed trait object.
