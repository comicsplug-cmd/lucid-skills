---
name: qa-testing
scope: What to test, at which level, and why a suite lies.
description: |
  How-to guidance for choosing what to test and at which level, writing unit tests that
  survive a refactor, using test doubles without letting a fake lie, testing integration
  seams against the real dependency, and diagnosing flaky tests. Use when writing tests,
  deciding a testing strategy, or when a suite is slow, brittle, or passing while
  production breaks.
---

# QA and Testing

Five guides. Search, then read the one that matches.

```sh
lucid search "mock or fake repository" --domain qa-testing
lucid retrieve qa-testing/test-doubles
```

The test pyramid is Mike Cohn's heuristic, popularised by Fowler: many unit tests, fewer integration, few
end-to-end. The trade-off it encodes is speed and precision against realism, and that matters more than the
proportions — a service with thin logic and heavy wiring legitimately inverts the shape.

How to test is here. What the code should do is its own domain; whether the change is reviewable is
`code-review`; the pipeline that runs the suite is `devops`.
