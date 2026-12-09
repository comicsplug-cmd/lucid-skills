---
id: strategy
component: strategy
domain: qa-testing
summary: Test where the risk is, and let coverage be a symptom rather than a target.
load_when: Deciding what to test, or a suite is large and still misses bugs — "what should I even test".
bends_when: the domain is new and the risk map is a guess — the strategy then tests the team's assumptions about risk rather than the risk
sources: [fowler-testpyramid, google-testing]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A test is a bet about which failure would matter.** The suite's shape encodes a model of risk; if the model is wrong, perfect coverage protects the wrong things. → Start from the failure and weight by cost, not by code volume.

**Coverage measures execution, not protection.** A line can be executed by an assertion-free test, so the number rises while the guarantee does not. → Read coverage as a symptom and delete tests that cannot fail.

**In a new domain the risk map is a hypothesis.** The strategy can only test the team's assumptions about where risk lives, so its first job is to buy information. → Spend the early tests on finding where the risk is.

## What good looks like

Each test exists because a specific failure would matter, and the suite fails when the behaviour it
protects breaks — no more and no less.

## How to

1. Start from the failure, not from the function. "If this breaks, what does the user see" ranks the work;
   a list of functions to cover does not.
2. Put each check at the cheapest level that can catch it. A unit test for arithmetic, an integration test
   for the query, one end-to-end test for the path a customer takes.
3. Weight the suite by cost of failure, not by code volume. Payment, permissions, and data deletion deserve
   more tests than a formatting helper, whatever the line counts say.
4. Read coverage as a symptom. Low coverage on a risky module is a finding; 100% coverage on a module with
   no assertions proves nothing. A coverage target produces tests that execute lines.
5. Keep one happy path end to end. It is the test that tells you the system is assembled, and the only one
   that catches wiring — so it earns its slowness once, not twenty times.
6. Delete tests that cannot fail. A test that passes when the implementation is stubbed out is documentation
   with a maintenance cost.

## Worked example

| Area | Failure cost | Level | Count |
|---|---|---|---|
| pricing arithmetic | wrong charge | unit | many |
| order query | wrong list | integration | several |
| checkout | no revenue | end-to-end | one |
| admin export | annoyance | manual | none |

The bottom row is a decision, not an oversight. Writing it down is what stops someone adding an
end-to-end test for it later.

## Variations

- **Test pyramid** as the default shape — many unit, fewer integration, few end-to-end. It is a heuristic
  from Cohn, and the trade-off it encodes (speed and precision against realism) matters more than the
  proportions.
- **Honeycomb** for a system that is mostly integration: services with thin logic and heavy wiring invert
  the shape, and pretending otherwise produces unit tests of glue.
- **Risk-based selection** under time pressure: test the paths that lose money or data, and write down what
  you skipped.

## Where this bends

Assumes the risk is known well enough to aim at. In a new domain the map is a hypothesis; the strategy should
buy information about where the risk is, not coverage of where it was assumed. `google-testing`

## Signals you got it wrong

- A suite that takes 40 minutes and nobody runs locally.
- Tests that break on every refactor without a behaviour change.
- A coverage number in a dashboard, and defects in the modules it says are covered.
- Two hundred end-to-end tests, one of which is the only one that ever catches anything.
