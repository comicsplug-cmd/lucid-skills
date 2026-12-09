# Calibration: a good answer

A flaky test is evidence of non-determinism in the system, not a reason to add
a retry. Run it in isolation and repeatedly, then run it again in the full
suite: that separates a test-order dependency from a real race.

- Look for the difference in environment first: time, locale, network, seeded
  data, parallelism.
- Quarantine with an owner and a date rather than deleting it outright, so it
  cannot become permanent and silent.
- If the flake is in shared infrastructure the repository does not own, pin the
  environment it depends on or remove the test.

Guidance: `qa-testing/Flaky`.
