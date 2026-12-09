---
id: failure-modes
component: failure
domain: architecture
summary: Design the response to down, slow and wrong separately, and keep the blast radius to a named set of features.
load_when: A dependency takes the product down, or a design review asks what happens when something fails — "the site went down because search was slow".
bends_when: the dependency fails slowly — every timeout fires at once and the retry storm is the outage
sources: [chaos, aws-wa]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Slow holds resources while fast fails cleanly.** A dependency that never answers consumes every thread and turns a partial problem into a full outage. → Enumerate down, slow, erroring and wrong separately and bound each call with a timeout and concurrency limit.

**One pool for every dependency lets the slowest set the throughput of all.** Search waiting on threads takes the ones checkout needs. → Isolate with bulkheads, a separate pool or queue per dependency.

**Degradation is a state the interface must render.** A cached listing or a hidden section is only a design if someone decided it before the incident. → Write the response next to each feature, including an honest error where no fallback exists.

**A circuit breaker that opens late has already queued the outage.** Waiting for certainty about health means requests piled up while the dependency was clearly unhealthy. → Fail fast once the signal is clear and shed low-priority load to protect the core.

**An experiment without an abort condition is a scheduled outage.** A steady-state hypothesis with no person allowed to stop it has no boundary. → Rehearse in staging with an abort trigger and a named owner, and close the postmortem with a system change.

## What good looks like

Each dependency's failure has a designed response, and one failing component costs a named set of features rather than the product. Degradation is a state the interface can render, and it has been exercised before the incident.

## How to

1. Enumerate four failure modes per dependency: down, slow, erroring, and returning wrong data. Slow is the one that takes systems down, because it holds every resource waiting.
2. Bound every call: a timeout, a concurrency limit, and a circuit breaker that fails fast once the dependency is clearly unhealthy rather than queueing behind it.
3. Decide the degradation per feature before the incident — cached content, a reduced feature, or an honest error — and write it next to the feature.
4. Isolate with bulkheads: a separate pool or queue per dependency, so a slow search cannot consume the threads the checkout needs.
5. Rehearse against a steady-state hypothesis in staging first, with an abort condition and a person allowed to pull it. An experiment with no abort is an outage you scheduled.
6. Make partial availability visible. A status surface that reports which features are degraded is more useful than one that says "up".
7. In the postmortem, name the failure mode, the missing bound, and the change that makes the next one smaller. A postmortem without an action is a story.

## Worked example

```
dependency: search
down     → results hidden, browse still works
slow     → 800ms timeout, fall back to cached category listing
erroring → breaker opens for 30s, requests fail fast
wrong    → last-known-good snapshot, flagged as stale
```

Four rows, because the four modes need four different answers.

## Variations

- **Load shedding** at the edge protects the core: reject a percentage of low-priority traffic rather than degrading everyone uniformly.
- **Cell-based architecture** limits blast radius by partitioning users into independent stacks; a failure takes one cell, not the fleet.
- **Graceful degradation** and **fail-fast** are both correct — the choice belongs to the feature, not to the platform.
- **Multi-region** reduces regional blast radius and introduces a data-consistency decision that is harder than the failover.

## Where this bends

Assumes the dependency fails fast. Where it fails slowly every timeout fires at once and the retry storm is the outage. `aws-wa`

## Signals you got it wrong

- One shared thread pool for every dependency, so the slowest one sets the throughput of all of them.
- No timeouts, and a queue that grows until memory does.
- "The whole site was down" reported for an outage of a feature nobody needed.
- Chaos experiments run only in production, or never.
- A postmortem that lists what happened and no change to the system.
