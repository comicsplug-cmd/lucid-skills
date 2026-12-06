> Source: The Rust Book ch. 11; cargo test documentation; proptest and cargo-mutants docs.
> last-checked: 2026-12-04 · applies-to: Rust 2021 edition, 1.75+

# Testing Strategy

## Layout

| Location | Kind | Can access private items |
|---|---|---|
| `#[cfg(test)] mod tests` in the same file | Unit | Yes |
| `tests/` directory | Integration — uses the crate as a dependency | No |
| `#[doc]` examples | Compile-and-run documentation | No |

- Unit tests live next to the code they test; that is idiomatic Rust, not a compromise.
- Integration tests in `tests/` exercise the public API only — which is exactly what a consumer sees.
- Doc examples are tests: `cargo test` runs them, so a stale example fails the build. Use them for the
  primary usage path.

## Async tests

```rust
#[tokio::test]
async fn expires_after_deadline() {
    tokio::time::pause();                 // virtual clock
    let fut = service.call(req);
    tokio::time::advance(Duration::from_secs(31)).await;
    assert!(matches!(fut.await, Err(Error::Timeout)));
}
```

- `#[tokio::test]` defaults to `current_thread`; add `flavor = "multi_thread"` only when the test needs
  real parallelism.
- **Never `sleep` in a test.** `tokio::time::pause()` plus `advance` makes timeout tests instant and
  deterministic.
- A test that spawns and does not join is a flaky test waiting to happen.

## Fixtures and builders

```rust
#[derive(Clone)]
struct UserBuilder { email: String, role: Role }
impl Default for UserBuilder { /* sensible defaults */ }
impl UserBuilder {
    fn admin(mut self) -> Self { self.role = Role::Admin; self }
    fn build(self) -> User { /* ... */ }
}
```

- A builder with defaults plus explicit overrides: the test states only what it cares about.
- Never share a mutable fixture between tests. Parallel execution exposes it immediately — that is a
  feature.
- Unique ids per test (`Uuid::new_v4()`) catch code that assumes a specific id.

## What to test

Rank by cost of failure, not by ease of coverage:

1. **Authorization decisions** — allow *and* deny paths.
2. **Money, quantities, units** — arithmetic errors are silent and compounding.
3. **Parsers at a trust boundary** — where malformed input becomes a vulnerability.
4. **Idempotency** — retries happen; duplicates are user-visible.
5. **Error mapping** — the domain error becomes the right status code.

## Property testing

For parsers, serialisers, and arithmetic, `proptest` finds the cases you did not imagine:

```rust
proptest! {
    #[test]
    fn roundtrip(input: String) {
        prop_assert_eq!(parse(&render(&input))?, input);
    }
}
```

The value is the shrinking: a failure arrives as a minimal counterexample, not a 4KB blob.

## Coverage and mutation

- Line coverage says what executed, not what was verified.
- **Mutation testing** (`cargo-mutants`) answers the real question: if the logic were wrong, would a test
  fail? Run it on money, permissions, and parsers — not the whole crate.
- A high coverage number with a low mutation score means tests execute code without checking it.

## Test hygiene

- One reason to fail per test; the failure message should name the broken expectation.
- `assert_eq!` over `assert!` so the failure prints both values.
- No network in unit tests. Ever.
- `#[ignore]` requires a reason and a tracking issue, or it is a deleted test with extra steps.
