---
id: flaky
component: flaky
domain: qa-testing
summary: A flaky test is a defect report about your system, and it is quarantined until fixed.
load_when: A test passes and fails without a code change — "the test passes when I run it alone".
bends_when: the flake is in shared infrastructure you do not own — quarantine becomes permanent, and the test should be removed or the environment pinned
sources: [google-testing, fowler-testpyramid]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A flaky test is evidence of non-determinism in the system.** The race or shared state it found exists in production too, so deleting the test deletes the evidence. → Quarantine with an owner and a date rather than deleting outright.

**Repetition locates the cause.** A test that fails alone has a timing assumption; one that fails only in the suite shares state with another test. → Run it both in isolation and in the full suite before fixing.

**A flake outside the repository cannot be fixed by editing the test.** A shared runner or a third-party sandbox keeps flaking for reasons no local patch reaches, so quarantine becomes permanent. → Remove the test or pin the environment it depends on.

## What good looks like

No test fails for a reason nobody understands, and a test that does is out of the blocking path with an
owner and a date.

## How to

1. Treat flakiness as a real defect. The test found a genuine source of non-determinism — a race, a shared
   fixture, a clock, a network — and that source exists in production too.
2. Reproduce before fixing: run it 50 times in a loop, in isolation and in the full suite. A test that only
   fails in the suite has shared state; one that fails alone has a timing assumption.
3. Look at the four usual causes in order: order dependence (shared mutable fixture), time (wall clock,
   timezone, timeout), concurrency (async work not awaited), and the environment (network, filesystem,
   locale).
4. Quarantine rather than delete. Move it out of the blocking suite, keep it running, and attach an owner
   and a date. Deleting it removes the only evidence of the bug.
5. Fix the cause, not the symptom. Raising the timeout makes a race slower, not absent; adding a retry
   hides the second-order bug it will cause later.
6. Track the rate. "Flaky" is a measurement — a test that fails 1 in 200 runs is a different problem from
   one that fails 1 in 3, and only the second blocks everyone.

## Worked example

```
test_checkout_completes  ✗ expected 'paid' got 'pending'
  → fails only in the full suite
  → the fixture writes to a shared table and a previous test left a row
  → fix: per-test transaction rollback, not a sleep
```

The `sleep(1)` that was there first made it fail 1 in 50 instead of 1 in 3, which is worse: it looked fixed.

## Variations

- **Deterministic clock and seeded randomness** as a project-wide rule, which removes most of the category at
  the source.
- **Bisect the order** automatically — run the suite in a different order and see which pair triggers it,
  instead of guessing.
- **Quarantine budget**: a small fixed number of slots, so a team cannot quietly accumulate a hundred.

## Where this bends

Assumes the flake is yours to fix. A shared runner, a clock, or a third-party sandbox flakes for reasons
outside the repository; quarantine becomes permanent and the test should go or the environment be pinned. `fowler-testpyramid`

## Signals you got it wrong

- "Just re-run it" as the documented remedy.
- A quarantine list that only grows.
- A timeout raised twice on the same test.
- Green locally, red in CI, and nobody has looked at why since March.
