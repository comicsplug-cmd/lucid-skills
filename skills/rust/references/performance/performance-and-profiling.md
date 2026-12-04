> Source: criterion and cargo-flamegraph documentation; `std::alloc` and perf tooling.
> last-checked: 2026-12-04 · applies-to: Rust 2021 edition, 1.75+

# Performance and Profiling

## Measure first

- `cargo bench` with `criterion` for micro-benchmarks: it handles warm-up, statistical significance, and
  regression detection across runs.
- `cargo flamegraph` (perf on Linux) for where time actually goes. Optimising a function that is 3% of
  runtime is the most common wasted afternoon.
- Release profile for any measurement. Debug builds are 10–100× slower and their hotspots are different.

```rust
fn bench_parse(c: &mut Criterion) {
    let input = std::hint::black_box(load_fixture());
    c.bench_function("parse", |b| b.iter(|| parse(black_box(&input))));
}
```

`black_box` prevents the optimiser from deleting the work you are trying to measure.

## Allocation discipline

The cheapest allocation is the one that does not happen.

| Instead of | Use | When |
|---|---|---|
| `String` parameter | `&str` | Read-only input |
| `Vec<T>` parameter | `&[T]` | Read-only input |
| Returning `String` | `Cow<'_, str>` | Sometimes borrowed, sometimes owned |
| `Vec` in a loop | `Vec::with_capacity` | Length is known or estimable |
| `format!` for concatenation | `write!` into a reused buffer | Hot path |
| `clone()` to satisfy the borrow checker | Restructure the borrow | Always worth one attempt |

- `Vec::with_capacity` avoids repeated realloc-and-copy; the growth strategy is amortised but not free.
- `SmallVec` / `ArrayVec` for collections that are usually tiny — measure before adopting; it is a
  dependency and a stack-size cost.
- An `Arc` clone is cheap but not free: an atomic increment per clone, and contention under heavy
  multi-threaded cloning.

## Common wins, in order of effect

1. **Algorithmic complexity.** O(n²) → O(n log n) beats any micro-optimisation.
2. **I/O batching.** One query for 1000 rows, not 1000 queries.
3. **Avoiding allocation in hot loops.**
4. **Monomorphisation bloat.** Excessive generics inflate the binary and hurt instruction cache; `dyn`
   can be faster in practice for cold paths.
5. **Lock contention.** A `Mutex` around a hot path serialises the whole service; measure with a
   contention profile, not intuition.

## Async-specific costs

- Each spawned task is an allocation plus scheduler bookkeeping. Spawning per item in a million-item
  stream is slower than batching.
- `select!` with many branches polls each; keep the branch count small in hot paths.
- A `tokio::sync::Mutex` is measurably slower than `std::sync::Mutex`; use the std one when the guard
  does not cross an `.await`.

## Compile-time performance

Generic-heavy designs cost build time as well as binary size:

- `#[inline(always)]` on a large function is usually a pessimisation; let the compiler decide.
- Splitting a crate into smaller crates parallelises compilation but adds link-time cost.
- `cargo build --timings` shows where the build spends its time; the answer is often one macro-heavy
  dependency.

## Reporting a performance claim

State all four, or the claim is not reproducible:

1. The command (`cargo bench --bench x`).
2. The before and after numbers, with the variance criterion reports.
3. The hardware and profile.
4. The workload — synthetic uniform data says little about a skewed real dataset.
