---
id: performance-testing
component: performance-testing
domain: qa-testing
summary: Model the load from real traffic, set thresholds that fail the build, and name the bottleneck rather than the number.
load_when: Load-testing before a launch — "we ran a load test and got a p95, now what".
bends_when: the test environment's data volume differs from production — the query plans differ, and the test measures a system nobody runs
sources: [k6-docs, fowler-testpyramid]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A throughput number describes the test's traffic, not the system.** Request mix, arrival shape, and data volume decide which bottleneck appears. → Build the load model from production traffic.

**A threshold is what turns a chart into a test.** Without a pass condition the run is a conversation, and the number can be read whichever way the reader wants. → Put thresholds in the script and name the bottleneck behind them.

**A load model transfers only if the data transfers.** At a fraction of production's volume the planner picks different plans, so a green threshold measures a system nobody runs. → Match data volume before trusting the result.

## What good looks like

The load model comes from production traffic — the request mix, the arrival pattern and the think time. The result is a pass or fail against thresholds, plus a named bottleneck that someone can act on.

## How to

1. Build the load model from production: which endpoints, in what proportion, arriving how. Hammering one endpoint at a thousand requests per second measures that endpoint, not the system.
2. Choose open or closed arrival deliberately. A closed model (fixed virtual users) hides queueing; an open model (arrival rate) reproduces a real spike.
3. Put thresholds in the script so the run is a gate: `p95 < 400ms`, `error rate < 1%`. A chart with no threshold is a conversation, not a test.
4. Separate four runs: smoke (does it work at all), load (expected peak), stress (where it breaks and how it fails), soak (does memory or a connection pool leak over hours).
5. Generate from outside the cluster and from the region users are in. A generator sharing CPU with the target measures the generator.
6. Watch the server while it runs — saturation, GC pauses, connection pools, queue depth. The client's p95 says it is slow; only the server says why.
7. Compare against a baseline on identical hardware. An absolute number with no baseline cannot be interpreted, and a regression needs both.

## Worked example

```js
export const options = {
  scenarios: { peak: { executor: 'ramping-arrival-rate', startRate: 50,
                       stages: [{ target: 400, duration: '5m' }], preAllocatedVUs: 100 } },
  thresholds: { http_req_duration: ['p(95)<400'], http_req_failed: ['rate<0.01'] },
};
```

The arrival rate is the production shape; the thresholds are the pass condition.

## Variations

- **Soak tests** find leaks that a five-minute run cannot: run for two hours at 70% load and watch RSS and connection count.
- **Stress to failure** is more useful than stress to a number — how the system fails (sheds, queues, crashes) decides the mitigation.
- **Production traffic replay** gives a realistic mix and brings production data with it; scrub it first.
- **Serverless** needs concurrency limits in the model, because the platform's scaling is the bottleneck before your code is.

## Where this bends

Assumes the load model transfers. At a tenth of production's data the planner picks different plans, so the
test measures a system nobody runs and the threshold passes for the wrong reason. `k6-docs`

## Signals you got it wrong

- One endpoint tested at a constant rate, reported as "the system handles 1000 rps".
- Load generated from inside the cluster, on the same nodes as the service.
- No thresholds, and a graph in a slide.
- A p95 with no baseline and no server metrics beside it.
- A test that passes in staging on hardware that is a third the size of production.
