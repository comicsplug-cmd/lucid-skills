---
id: experimentation
component: experimentation
domain: analytics
summary: Write the decision rule before the test, and size the sample from the effect you need to detect.
load_when: Running an A/B test — "the test was flat and we shipped anyway because the trend looked good".
bends_when: the metric is a ratio of two random variables — the sample size for a mean understates what a conversion rate needs
sources: [kohavi, ga4]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A test with no failure condition cannot fail.** "Does this work better" ends with a ship decision whatever the result, because there was no threshold to cross. → Write the change, metric, direction and minimum effect before the first visitor is exposed.

**A test sized for a large effect reads noise as a finding.** A three-percent minimum effect has little power against a half-percent truth, so a significant-looking result is mostly variance. → Size from the smallest effect worth acting on and report the interval rather than the point estimate.

**The randomisation unit must match the intervention.** Network or social effects leak between users assigned to different arms, so user-level splitting understates the variance. → Choose user, session or cluster from how the change propagates.

**Repeated looks inflate false positives.** Checking a fixed-horizon test daily and stopping on significance turns a five-percent error rate into something far larger. → Fix the peeking policy before launch and use a sequential design when daily looks are required.

**A metric with no stopping rule is decoration.** Guardrails that are measured but not wired to a decision cannot stop a harmful variant. → Attach each guardrail to a threshold that halts the test and record the decision including no change.

## What good looks like

The hypothesis names a change, a metric and a direction. Sample size comes from the smallest effect worth acting on. The decision rule — including what counts as no result — is written down before the first visitor is exposed.

## How to

1. State the hypothesis as change, metric, direction: "a shorter checkout raises completed orders by 3%". A test of "does the new design work better" cannot fail.
2. Compute the sample size from the minimum detectable effect, the baseline rate and 80% power. A test sized to detect 3% will report noise as a finding if the real effect is 0.5%.
3. Choose the randomisation unit to match the intervention: user for a feature, session for a page change, cluster for anything with network or social effects.
4. Fix one primary metric and add guardrails — latency, error rate, refunds, unsubscribes — that can stop the test regardless of the primary result.
5. Decide the peeking policy before launch. If you will look daily, use a sequential design built for it; repeated fixed-horizon checks inflate false positives.
6. Run in whole weeks to cover weekday effects, and log any instrumentation change mid-flight — a metric redefinition mid-test invalidates the comparison.
7. Report the effect with a confidence interval and record the decision, including "no change", so the same test is not run again next quarter.

## Worked example

```
baseline 4.2% conversion, MDE 3% relative → 38k per arm
primary completed_orders   guardrails p95 latency, refund_rate
decision ship if CI lower bound > 0, else keep control
```

## Variations

- **Switchback tests** alternate treatments over time for marketplace or pricing questions where user-level splitting leaks.
- **Interleaving** ranks two result sets in one session and detects relevance differences with far less traffic than an A/B test.
- **Holdout groups** measure cumulative effect over months, which is the only way to see a metric that decays after launch.
- **Bayesian designs** answer "probability B beats A" directly; they do not remove the need for a pre-registered decision rule.

## Where this bends

Assumes the metric is a mean. A conversion rate is a ratio of two random variables, and the sample size for a mean understates what it needs. `kohavi`

## Signals you got it wrong

- The test stopped the moment the result looked significant.
- A 0.2% lift reported as a win on a test sized for 3%.
- Three primary metrics, and the best-looking one in the summary.
- Guardrails measured but not wired to any stopping rule.
- The same experiment re-run because nobody recorded the last decision.
