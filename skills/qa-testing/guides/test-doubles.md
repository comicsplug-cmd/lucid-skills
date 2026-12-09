---
id: test-doubles
component: test-doubles
domain: qa-testing
summary: Prefer a fake that behaves, and treat a mock as a claim about interaction.
load_when: A test needs a database, a clock, a network call, or a collaborator — "the test needs a real server".
bends_when: the dependency's own behaviour is the subject — a fake asserts your model of the database, and the model is what is wrong
sources: [fowler-mocks, google-testing]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A double is a stand-in with a specific job.** A dummy, stub, spy, mock, and fake answer different questions, so calling all of them mocks hides which question is being asked. → Name the double for the job it does.

**A fake's behaviour is your model of the dependency.** When the dependency's semantics are the subject — isolation, ordering, retries — the test confirms the model rather than the truth. → Run the same contract against the real implementation.

**An interaction assertion fits only when the interaction is the requirement.** "Exactly one email" is a real requirement; a call count on an internal method is an implementation detail. → Verify state where you can, and interaction where you must.

## What good looks like

The double stands in for something expensive or non-deterministic, and the test still fails when the real
collaborator's behaviour would break it.

## How to

1. Name the double for what it does, using the standard vocabulary: **dummy** (unused argument), **stub**
   (canned answers), **spy** (records calls), **mock** (expects calls), **fake** (a working lightweight
   implementation).
2. Prefer a fake where one is cheap: an in-memory repository, a fixed clock, a local queue. It exercises the
   caller against real behaviour instead of against your assumptions about it.
3. Use a mock when the interaction *is* the requirement — "must send exactly one email", "must not call the
   payment API twice". Interaction assertions are appropriate exactly there.
4. Keep mocks at the boundary of your own code. Mocking a third-party client is normal; mocking your own
   class to test another of your own classes usually means the seam is in the wrong place.
5. Verify state where you can, interaction where you must. A mock that asserts call order couples the test
   to the implementation and breaks on every refactor.
6. Leave the thing under test undoubled: a test that stubs the method it claims to test passes forever.

## Worked example

| Collaborator | Double | Why |
|---|---|---|
| Postgres | fake repository (dict) | fast, real behaviour of the caller |
| clock | fixed clock | determinism, no sleeping |
| payment provider | stub returning approved/declined | we do not want a real charge |
| email sender | mock expecting one call | the requirement is "exactly one" |
| the class under test | none | doubling it makes the test vacuous |

## Variations

- **Contract tests against the fake** — run the same suite against the fake and the real implementation, so
  the fake cannot drift from reality unnoticed.
- **Recorded fixtures** (a saved HTTP response) when the collaborator cannot run in CI; refresh them on a
  schedule, or they become fiction.
- **Test containers** for the real database when the query is the thing being tested — a fake repository
  cannot tell you whether the index is used.

## Where this bends

Assumes the fake's behaviour is known. When the dependency's semantics are the subject — isolation, ordering,
retries — a fake asserts your model of it, and the model is what is most likely wrong. `fowler-mocks`

## Signals you got it wrong

- A test with six mocks and no assertion on a value.
- A suite that passes while the real integration is broken — the fake lied and nobody checked.
- `verify(mock).method()` on a method the test itself called.
- Refactoring changes no behaviour and forty tests break.
