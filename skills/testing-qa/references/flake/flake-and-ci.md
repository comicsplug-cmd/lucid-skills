# Flake and CI

## Flake taxonomy

| Cause | Symptom | Fix |
|---|---|---|
| **Time** | Fails at month end, midnight, or in another timezone | Inject a clock; never call `now()` in a test |
| **Order** | Passes alone, fails in the suite | Remove shared mutable state; randomize order deliberately |
| **Async timing** | Fails under load, passes locally | Wait on a condition, not a duration |
| **Network** | Fails intermittently, passes on retry | Mock at the boundary; no network in unit tests |
| **Randomness** | Different data each run | Seed the generator, or make the test independent of the value |
| **Resource** | Fails when parallel, or after many runs | Isolate ports, temp dirs, and database schemas per worker |
| **Environment** | Passes in CI, fails locally (or reverse) | Pin versions; the difference is the bug |
| **Assertion on unstable output** | Fails on formatting, whitespace, map order | Assert on structure, or sort before comparing |

## Diagnosis order

1. **Reproduce alone, then in the suite.** Alone-and-passing means shared state.
2. **Run it ten times.** A flake that does not reproduce in ten runs is still a flake; note the rate.
3. **Look for the sleep.** `sleep` is the most common cause and the easiest to spot.
4. **Check for an unawaited async operation.** The assertion ran before the effect.
5. **Check for a real bug.** Sometimes the flake is the product being non-deterministic, and the test is
   correctly reporting it. Do not silence that.

## Quarantine policy

A flaky test is worse than a missing test: it teaches the team to ignore red.

```
Quarantined: 2026-12-03  owner: @name  expires: 2026-12-17
Reason: fails ~1 in 15 on CI under parallel load; suspected shared DB schema
Tracking: ISSUE-1234
```

- **Quarantine within one working day** of the second unexplained failure.
- **Every quarantine has an owner and an expiry.** Unexpired quarantine is a bug with a deadline.
- **At expiry: fix or delete.** There is no third option. A permanently skipped test is dead code that
  looks like coverage.
- **Report the quarantine count** in the pipeline summary. A growing number is the signal that the suite
  is decaying.

## Suite speed

| Target | Budget |
|---|---|
| Unit suite | Under 10s locally — the threshold for "run on save" |
| Pre-merge total | Under 5 minutes |
| Nightly | Unlimited, but reported |

Techniques, in order of effect:

1. **Remove network calls.** Usually the dominant cost.
2. **Parallelize by file**, with per-worker isolation (separate schema, separate port).
3. **Reuse expensive setup** where the framework supports it safely — a container started once per
   session, not per test.
4. **Delete tests that assert nothing** or duplicate another test.
5. **Split the suite**: fast subset on every save, full suite pre-push, everything nightly.

## CI gates

| Stage | Blocks merge? | Content |
|---|---|---|
| Lint and format | Yes | Style is automated, so review does not spend attention on it |
| Unit tests | Yes | Fast, deterministic |
| Type check | Yes | Types are the cheapest test that exists |
| Integration tests | Yes | Against real dependencies in containers |
| Security scan | Yes, on new high findings | `cybersecurity` sets the threshold |
| Coverage on changed code | Yes, on a floor | A floor, not a target |
| End-to-end | Yes, on critical paths only | Keep it under ~10 minutes |
| Performance | Nightly, with a regression alert | Not a merge gate unless it is the product |

A gate that can be bypassed with a label is not a gate. If bypass exists, log every use and review the
log monthly.

## Coverage and mutation

- **Coverage** says which lines executed. It does not say whether anything was verified.
- **Changed-code coverage** is the useful form: did the new logic get exercised?
- **Mutation testing** answers the real question: if the logic were wrong, would a test fail? It is slow,
  so run it on the critical modules only — money, permissions, parsers.
- A high coverage number with a low mutation score means the tests execute code without checking it.
