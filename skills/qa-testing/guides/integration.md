---
id: integration
component: integration
domain: qa-testing
summary: Test the seam with the real thing on one side, because that is where the assumptions break.
load_when: Code talks to a database, a queue, an HTTP dependency, or another service — "it works until it hits the database".
bends_when: the real dependency cannot run in the test — a payment provider or a mainframe — and a contract test proves the shape, not the behaviour
sources: [google-testing, fowler-mocks]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A fake is a claim about the real dependency.** The test passes when the claim holds, which is exactly when it tests nothing about the dependency itself. → Keep one test against the real thing at every seam.

**Transaction boundaries are where unit tests cannot reach.** A constraint violation or a rollback is a property of the database, not of the code calling it. → Test the boundary explicitly against a real collaborator.

**A dependency that cannot be stood up limits the question to shape.** A contract test against a recorded schema proves the message fits, not that the provider behaves as assumed. → Say which claim the test cannot make.

## What good looks like

Each seam has at least one test that runs against the real collaborator, and it fails when the contract
between the two sides changes.

## How to

1. Use the real dependency where it is cheap and local: a database in a container, a queue in a container, a
   filesystem in a temp dir. The point of the test is that your assumptions about it are checked.
2. Keep the real dependency at the edge. One integration test for the repository, and the rest of the suite
   on the fake — the repository test is what keeps the fake honest.
3. Test the transaction boundary explicitly: what happens on a constraint violation, on a rollback, on a
   duplicate key. These paths are the ones unit tests cannot reach and production finds.
4. For an HTTP dependency, run the provider's contract against a stub built from the recorded schema, and
   one test against the real sandbox when it exists. The stub catches shape changes; the sandbox catches
   behaviour.
5. Give each test its own data, created and cleaned in the test. A shared fixture across integration tests
   is the most common source of order dependence.
6. Time-box them and keep them out of the fast loop. An integration suite that runs in CI on every push is
   fine; one that runs before every local save is not.

## Worked example

```python
def test_duplicate_reference_is_rejected(db):          # real Postgres, container
    repo = InvoiceRepo(db)
    repo.create(tenant=1, reference="INV-001")

    with pytest.raises(UniqueViolation):
        repo.create(tenant=1, reference="INV-001")
```

A fake repository returns whatever the author believed Postgres does. This test is the one that would have
caught the missing unique constraint.

## Variations

- **Testcontainers** for a disposable database per run, which removes the shared-instance problem entirely.
- **Consumer contract tests** at a service boundary, so the provider's CI fails before the consumer does.
- **Sandbox against a third party** for the few cases where behaviour matters and the API is stable enough
  to depend on — kept minimal, because a third-party sandbox is the flakiest dependency you can have.

## Where this bends

Assumes the real dependency can be stood up. Where it cannot — a payment provider, a mainframe — a contract
test against a recorded schema is the strongest available, and it proves the shape, not the behaviour. `google-testing`

## Signals you got it wrong

- Integration tests skipped in CI "for speed", so they only run when someone remembers.
- Every test creating data and no test cleaning it up.
- A fake repository whose behaviour nobody has compared to the real one since it was written.
- A passing suite and a constraint violation in production.
