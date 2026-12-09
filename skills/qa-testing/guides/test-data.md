---
id: test-data
component: test-data
domain: qa-testing
summary: Let each test create the state it needs through a documented path, and never depend on a row another test left behind.
load_when: Tests share a database, or a suite passes alone and fails together — "it works locally but not in CI".
bends_when: the state is expensive to create — a provisioned tenant or a signed document — and per-test creation dominates the runtime
sources: [fowler-testpyramid, google-testing]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A fixture hidden in a file hides which field mattered.** The test's preconditions become unreadable, so a failure cannot be located from the test body. → Build state through factories with overridable fields.

**Shared state is a coupling between tests that none of them declared.** Two tests that pass alone and fail together are reading or writing the same row. → Create and clean the state each test needs.

**Per-test creation fails when the state is expensive.** A provisioned tenant or a signed document costs more than the test it supports; a template snapshot preserves isolation without the bill. → Template the expensive state instead of sharing a row.

## What good looks like

A test states the state it needs in the test body, creates it, and asserts on what it created. Running the suite twice in a row produces the same result, and running it in parallel does not change it.

## How to

1. Use factories that build a valid object with overridable fields. `buildUser({ plan: 'pro' })` makes the state explicit and the test readable; a 40-line fixture hides which field mattered.
2. Seed through the API or a fixture endpoint rather than through the UI. The UI path is slow and breaks whenever a form changes.
3. Isolate by construction: a schema per worker, a transaction rolled back after each test, or a unique tenant per test. Shared rows are the most common source of flakiness.
4. Assert on the entity you created, not on a total count. Counts break the moment two tests run in parallel.
5. Anonymise any copy of production data before it leaves the production account. Keep the shape, replace the identifiers — a masked dump is the only safe copy.
6. Include the awkward values on purpose: empty strings, emoji, right-to-left text, ten-thousand-character fields, leap days, DST boundaries.
7. Reset between tests. A test that depends on ordering is a test that fails when the runner changes.

## Worked example

```python
def test_invoice_totals(tx):
    customer = factory.customer(currency="EUR")
    inv = factory.invoice(customer, lines=[(2, Decimal("19.99"))])
    assert inv.total == Decimal("39.98")   # asserts on its own row
```

The factory call is the precondition; nothing outside the test can change it.

## Variations

- **Snapshot databases** restore a known baseline quickly and go stale as the schema moves; they suit large reference data, not per-test state.
- **Synthetic data generators** produce volume for performance tests; they do not replace a hand-written edge case.
- **Contract fixtures** (a recorded provider response) test the integration without the provider, and need a refresh policy.
- **Shared staging data** is the anti-pattern most teams arrive at; if it is unavoidable, make every test create a uniquely-named tenant.

## Where this bends

Assumes state is cheap to create. Where a fixture needs a provisioned tenant or a signed document, per-test
creation dominates runtime; the answer is a template snapshot, not a shared row. `fowler-testpyramid`

## Signals you got it wrong

- Tests that fail on the second run and pass on the first.
- A fixture file with 200 rows, of which the test needs three fields.
- Assertions on `len(results)` in a suite that runs in parallel.
- A production dump restored into staging with real email addresses in it.
- Test order dependence, discovered when someone adds a test alphabetically earlier.
