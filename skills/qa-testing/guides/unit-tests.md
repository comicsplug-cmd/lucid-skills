---
id: unit-tests
component: unit-tests
domain: qa-testing
summary: One behaviour per test, named for the rule it protects, and deterministic by construction.
load_when: Writing a unit test, or a test suite is hard to read or randomly red — "how do I write a good test".
bends_when: the behaviour is a sequence of interactions — splitting it into one assertion per test removes the ordering that is the requirement
sources: [google-testing, fowler-testpyramid]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A test name is the failure report.** When a test fails, the name should identify the broken rule without opening the file. → Name for the rule rather than the function or a sequence number.

**Determinism is a property of construction, not of repetition.** A clock, a seed, or shared state left implicit makes the result depend on when the test happens to run. → Inject time, seed randomness, and isolate mutable state.

**One assertion per test assumes the requirement is one fact.** A stateful component's requirement is an order — create, then close, then read — and splitting removes the only thing that could fail. → Keep the sequence in one test when the order is the behaviour.

## What good looks like

A failing test names the behaviour that broke without opening the file, and re-running it gives the same
answer every time.

## How to

1. One behaviour per test. When it fails you should know what broke from the name alone — `rejects_expired_token`, not `test_token_2`.
2. Structure as arrange, act, assert, with a blank line between them. If the act is hard to find, the test is
   testing two things.
3. Assert on outcomes, not on steps. The result or the state that matters, rather than the sequence of calls
   that produced it — steps change on every refactor.
4. Make it deterministic by construction: no wall clock (inject a clock), no random without a seed, no
   dependence on test order, no network, no shared mutable fixture.
5. Keep one reason to fail. A test with five assertions on five behaviours reports one failure and hides
   four.
6. Let the test fail once before you trust it. Comment out the implementation and confirm it goes red;
   a test that passes either way is measuring nothing.

## Worked example

```python
def test_rejects_token_expired_one_second_ago():
    clock = FakeClock(now=T0)
    token = issue(clock=clock, ttl=60)
    clock.advance(61)

    result = verify(token, clock=clock)

    assert result == Invalid("expired")
```

The fake clock is what makes this a test rather than a coin flip. The name says the rule, so a failure
needs no investigation to locate.

## Variations

- **Property-based tests** for arithmetic, parsing, and serialisation: assert the invariant over generated
  inputs, and let the framework find the counterexample.
- **Snapshot tests** for large structured output, with a reviewed diff — useful, and dangerous when the
  snapshot is regenerated without reading it.
- **Characterisation tests** before refactoring untested code: pin the current behaviour, including the
  parts you suspect are wrong, so the refactor is provably behaviour-preserving.

## Where this bends

Assumes behaviour decomposes into single assertions. A stateful component's requirement is an order — create,
then close, then read — and splitting it across tests removes the only thing that could fail. `google-testing`

## Signals you got it wrong

- A test that fails intermittently and gets re-run until green.
- Test names like `test1`, `test_works`, or `test_service`.
- Ten assertions in one test, so a failure tells you which function broke but not which rule.
- Tests that pass with the implementation deleted.
