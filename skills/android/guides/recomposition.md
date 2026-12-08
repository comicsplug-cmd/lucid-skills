---
id: recomposition
component: recomposition
domain: android
summary: Recomposition is cheap until it is not; make composables skippable before optimising anything.
load_when: The UI janks, a list scrolls badly, or a recomposition count looks wrong — "scrolling is laggy".
bends_when: the composable is stable but its lambda is not — the lambda captures a changing value and recomposition returns
sources: [compose-performance, compose-state, skydoves, zachklipp]
verified: 2026-12-07
recheck_by: 2027-12-07
---

## What good looks like

Composables take stable parameters, so Compose can skip them when their inputs are unchanged. Jank is
diagnosed from a measurement — recomposition counts and a trace — rather than from a guess about which
`remember` is missing.

## How to

1. **Make parameters stable.** A `data class` whose fields are all `val` and of stable types is
   stable. A class with a `var`, or with a `List` of an unstable type, is not, and everything that
   takes it recomposes.
2. **Mark collections honestly.** `List<T>` is an interface with no stability guarantee. Use
   `ImmutableList` or `kotlinx.collections.immutable`, or annotate with `@Immutable` only when it is
   actually true.
3. **Key your lists.** `items(orders, key = { it.id })`. Without a key, inserting at the top makes
   every row below it a different item and every row recomposes.
4. **Defer reads.** Pass lambdas instead of values where the read can happen later, so a change
   invalidates the smallest scope that reads it.
5. **Measure before and after.** The layout inspector's recomposition counter says which composable and
   how often; a Perfetto or Studio trace says whether it causes the frame miss.
6. **Do not optimise the first frame.** Startup is class loading, DI graph construction and first
   composition; fixing recomposition will not move it.

## Worked example

```
Symptom  a 200-row list drops frames on scroll.
Guess    "the row composable is heavy" -> rewrite it, no change.

Measure  recomposition counts: 200 rows recomposing per frame.
Cause    items(orders) with no key, and the row takes a
         List<Discount> from an unstable model class.

Fix      items(orders, key = { it.id })
         Discount list -> ImmutableList<Discount>
Result   ~3 rows recompose per frame.
```

The rewrite was wasted work; the measurement would have found the key in a minute.

## Variations

- **Strong skipping** — the compiler now skips some unstable parameters, so older `@Stable`-everywhere
  advice is over-application. Check the mode before annotating.
- **Animation** — an animated value read in a composable invalidates it per frame by design. Read it
  in a `graphicsLayer` block so only the draw phase changes.
- **Text fields** — a hoisted text field recomposes its whole screen per keystroke. Keep the value
  local and sync on debounce.
- **Lists inside scrollable columns** — a `LazyColumn` inside a `Column` with `verticalScroll`
  measures every child; give it a fixed height or restructure.

## Where this bends

Assumes the composable is stable. Where its lambda is not, it captures a changing value and recomposition returns. `compose-performance`

## Signals you got it wrong

- You added `remember` without measuring and nothing changed.
- Row content recomposes when an unrelated field of the model changes.
- Scrolling is smooth in debug and janky in release, or the reverse.
- The list has no keys, and reordering is visibly wrong.
