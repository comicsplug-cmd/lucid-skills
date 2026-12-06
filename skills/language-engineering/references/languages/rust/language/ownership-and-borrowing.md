> Source: The Rust Programming Language, the Rust Reference, and std documentation (doc.rust-lang.org).
> last-checked: 2026-12-04 · applies-to: Rust 2021 edition, 1.75+

# Ownership and Borrowing

## Diagnosing borrow-checker friction

The compiler is usually right, and the error is usually a data-model problem surfaced late. Four
questions, in order:

1. **Who actually owns this value?** If two places both need to mutate it, one of them should not.
2. **How long does the borrow really need to live?** Often shorter than written — scope it down to the
   statement that needs it.
3. **Is this shared-read or mutate?** `&T` for reads; `&mut T` or interior mutability (`Cell`,
   `RefCell`, `Mutex`, `RwLock`) for writes, with a stated reason for each.
4. **Am I modelling a graph?** Then the answer is indices (`Vec` plus `usize` ids), an arena, or
   `Rc<RefCell<_>>` — not more `&`.

### Symptom → cause → fix

| Symptom | Usual cause | Fix |
|---|---|---|
| "cannot borrow as mutable more than once" | Two mutable borrows overlap in time | Shorten the first scope; split the struct |
| "does not live long enough" | Returning a reference to a local | Return owned data, or take `&mut` as an out-param |
| "cannot move out of borrowed content" | Consuming through `&` | `Clone` deliberately, or change the signature to take ownership |
| Lifetime error inside a closure | Closure captures a borrow it outlives | `move` the capture, or shorten the closure's life |
| Self-referential struct | Storing a value and a borrow of it | Store an index, or use `ouroboros` / `self_cell` with a reason |

## Lifetimes

- **Elision covers most cases.** One input reference → output inherits it. `&self` methods → output
  inherits `&self`. Writing lifetimes on every function means the API is over-borrowed.
- **Prefer owned or `Cow` at boundaries** where the caller's lifetime is not obvious.
- **A named lifetime is documentation.** `fn parse<'a>(input: &'a str) -> Token<'a>` states that the
  token borrows the input — a contract the compiler now enforces.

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
    fn url(&self) -> String { /* only reachable after publishing */ }
}
```

Newtypes for units and identities, so the compiler refuses to mix seconds with milliseconds, or one
entity's id with another's:

```rust
struct UserId(u64);
struct OrderId(u64);
```

## Interior mutability, chosen deliberately

| Type | Use | Cost |
|---|---|---|
| `Cell<T>` | Copy types, single-threaded | No borrow checking at all |
| `RefCell<T>` | Single-threaded mutation behind `&` | Panics at runtime on a double borrow |
| `Mutex<T>` | Cross-thread mutation | Blocking; deadlocks if lock order is inconsistent |
| `RwLock<T>` | Read-heavy cross-thread | Writer starvation under load |
| `AtomicUsize` etc. | Counters, flags | Only one word; no compound invariants |

Reach for these when the borrow checker is *correct* that the aliasing is real — not to silence it.

## `Send` and `Sync`

- `Send`: safe to move to another thread.
- `Sync`: safe to share `&T` across threads.
- `Rc` is neither; `Arc` is both when `T` is. `RefCell` is `Send` but not `Sync`; `Mutex` is both when
  `T: Send`.
- A type is only as thread-safe as its least thread-safe field. `PhantomData<*const ()>` removes
  auto-traits on purpose — say why when you use it.
