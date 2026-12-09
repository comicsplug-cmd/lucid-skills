---
id: test-review
component: tests
domain: code-review
summary: Check that the test would fail without the change, and that it asserts on behaviour rather than on the implementation.
load_when: A pull request includes tests — "the tests pass, so it must be covered".
bends_when: the assertion is a snapshot — it fails on any change and passes on a wrong one that keeps the shape
sources: [google-review, fowler-testpyramid]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A test is a guard only if it fails without the fix.** A test that passes against both old and new code is documentation with a runtime cost. → Ask what would break if the production change were reverted.

**Assertions on steps couple the test to a structure that will change.** Call counts and private methods describe the implementation rather than the behaviour the caller depends on. → Assert on observable outcomes that survive a refactor.

**A snapshot records shape, not correctness.** It fails on any change and passes on a wrong output that keeps the shape, so it cannot distinguish a regression from an intended change. → Review the snapshot diff as the assertion itself.

## What good looks like

Every test in the diff would fail if the production change were reverted. The assertions describe observable behaviour, and the test would survive a refactor that keeps that behaviour.

## How to

1. Read the test first and ask what it would catch. A test that passes against the old code as well as the new one is documentation, not a guard.
2. Check the assertion, not the setup. `expect(result).toBeDefined()` passes for almost any implementation, including a broken one.
3. Look for the boundary the change affects: empty input, the maximum, the duplicate submission, the concurrent writer, the failure path. Those are the cases a bug report will name.
4. Reject tests coupled to implementation — mock call counts, private methods, internal ordering. They break on every refactor and catch nothing.
5. Check that the mock is not the thing under test. A test that asserts a mock was called proves the code calls the mock, which the code plainly does.
6. Ask whether the test data would pass for the wrong reason: a fixture that already contains the expected value can make an assertion true regardless of the code.
7. Require a regression test with every bug fix, in the same commit. A fix without one reopens eventually.

## Worked example

```js
// asserts the call, not the outcome
expect(repo.save).toHaveBeenCalled();

// asserts the outcome the caller depends on
expect(await getOrder(id)).toMatchObject({ status: 'confirmed' });
```

The second survives a change of repository, a change of ORM, and a change of database.

## Variations

- **Snapshot tests** catch unintended change and hide intended change in a large diff; review the snapshot diff, not the test file.
- **End-to-end tests** in a pull request are slow to review; check the selector strategy and the assertion, and leave the journey design to the suite owner.
- **Property-based tests** need the generator reviewed as carefully as the assertion — a generator that cannot produce the failing case proves nothing.
- **Deleted tests** deserve a reason in the description. A deleted test is a removed guarantee.

## Where this bends

Assumes the assertion means something. A snapshot fails on any change and passes on a wrong one that keeps the shape. `fowler-testpyramid`

## Signals you got it wrong

- New production code and no new test, with "existing tests still pass" as the justification.
- A test asserting on a mock's call count.
- Coverage increased, and the new lines are assertions on `toBeDefined()`.
- A flaky test deleted rather than fixed.
- A bug fix merged without the reproduction that failed before it.
