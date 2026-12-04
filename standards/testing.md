# Testing Baseline

Deliberately thin. **Test strategy, coverage policy, tooling choice, and test-suite architecture
belong to `testing-qa`.** This file holds only the rules that every domain skill's test guidance
must satisfy, so that `rust`, `web`, `backend`, `android`, and the rest cannot each invent a
different bar.

## The eight rules

1. **Deterministic.** Same input, same result, every run, in any order. A test that depends on
   wall-clock time, network, locale, timezone, or iteration order of a hash map is broken.
2. **Isolated.** No shared mutable state between tests. No ordering dependency. A test that only
   passes after another test ran is a defect in the test, not a pass.
3. **Fast by default.** The unit suite must be runnable on every save. Slow, network-touching, or
   end-to-end tests live in a separate suite with a separate command.
4. **Named for the behavior.** `rejects_expired_token` — not `test_auth_2`. The failure message
   should tell a reader what broke without opening the file.
5. **One reason to fail.** A test asserts one behavior. Multiple unrelated assertions hide which
   one broke.
6. **No sleeps.** Wait on a condition, an event, or a fake clock. `sleep(2)` is a flaky test with
   a delay attached.
7. **Fixtures are explicit.** Build the exact state the test needs; do not inherit a giant shared
   fixture that hides the dependency.
8. **Assert on observable behavior**, not on private internals or call counts of collaborators,
   unless the interaction *is* the contract.

## Coverage

Coverage is a **diagnostic**, not a target. Read it to find untested branches in code that matters;
never write assertion-free tests to raise a number. A meaningful target is stated per project by
`testing-qa`, and it applies to changed code, not the whole repository.

## What must never be untested

- Authorization decisions (positive and negative).
- Money, quantity, and unit arithmetic.
- Parsers and serializers at trust boundaries.
- Migrations and rollback paths.
- Error handling for expected failures.

## Verification requirement

A claim that something "works" requires a command output in the current session. See
`docs/skill-boundaries.md` §2 and the `code-review` verification gate.
