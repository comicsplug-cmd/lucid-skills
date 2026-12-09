---
id: rollout
component: rollout
domain: devops
summary: Release to a slice, watch one signal, and be able to undo it in seconds.
load_when: Deploying a change that could fail, or a rollback that took too long — "the deploy broke everything".
bends_when: the change includes a schema migration — a canary cannot roll back once the new code has written the new shape
sources: [k8s-docs, sre-book]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**A rollout without a stated abort condition continues by default.** Five percent of traffic decides nothing unless someone defined what bad looks like before it started. → Write the threshold and window before the first slice.

**The blast radius of a slice is the reason to take one.** Five percent of real traffic finds what staging cannot and costs five percent to be wrong. → Choose the strategy from the risk and scale the slice by how much failure is recoverable.

**Reversibility depends on the state the code wrote.** A canary cannot unwrite a new schema shape even after reverting the artifact. → Expand the schema and deploy code separately so each step can be undone.

**Rollback from a moved branch is a rebuild, not a revert.** The artifact you need is the one that was running before, not something reconstructed from current source. → Keep the previous digest and automate the obvious rollback.

**Separating shipped from enabled removes the deadline.** A flag lets the deploy be safe while the behavioural decision waits for evidence. → Deploy behind a flag and give it an owner and a removal date.

## What good looks like

The new version takes a fraction of traffic, one metric decides whether it continues, and reverting is a
single action that takes seconds rather than a rebuild.

## How to

1. Pick the strategy from the risk, not preference:

   | Strategy | Serves | Cost | Use when |
   |---|---|---|---|
   | Rolling | gradual replacement | two versions briefly | stateless, backwards-compatible |
   | Blue/green | two environments, instant switch | double infrastructure | cutover must be atomic |
   | Canary | a traffic slice | needs routing | the change is risky or hard to test |
   | Feature flag | one path, dark | flag debt | change separable from deploy |

2. Define the abort signal **before** the rollout: error rate, p99 latency, or a business metric, with a
   threshold and window. A rollout with no stated abort condition continues by default.
3. Make the schema and code changes separate deploys. Expand the schema first (see
   `domains/database/guides/migrations.md`), so old and new code both run against it.
4. Keep the previous artifact. Rollback is redeploying a known digest, not rebuilding from a branch
   that has moved on.
5. Automate the rollback for the obvious case: a failed health check or breached threshold reverts
   without a human.
6. Deploy behind a flag when the code is ready before the decision. That separates "shipped" from
   "enabled" and removes the deadline pressure.

## Worked example

```
canary 5%  →  observe 10 min  →  error_rate < 1% and p99 < 400ms?
   yes → 25% → 50% → 100%
   no  → revert to previous digest, page the on-call
```

Five percent of real traffic finds what staging cannot, and 5% of the blast radius is recoverable.

## Variations

- **Blue/green** when the two versions cannot coexist — a breaking protocol change, a singleton consumer.
  The cost is both environments during the window.
- **Feature flags** for a change whose risk is behavioural, not infrastructural. The deploy is
  safe; the flag is the risk, and it can be turned off per-tenant.
- **Rolling with `maxUnavailable: 0`** when capacity allows, so new pods are ready before old ones go.
  Slower, no capacity dip.
- **Database-first, code-second, cleanup-third** for anything touching persisted shape — three deploys,
  each reversible.

## Where this bends

Assumes the change is reversible. With a schema migration a canary cannot roll back once new code wrote the new shape. `k8s-docs`

## Signals you got it wrong

- A rollout with no abort threshold — it completed because nobody watched.
- Rollback requires a rebuild — the previous artifact was not kept, or the branch moved.
- Errors only at 100% of traffic — the canary was too small, or the window too short.
- Two versions live for hours because a stateful consumer cannot handle both — a design constraint
  found at the worst moment.
- A flag enabled in production with no owner and no removal date — debt that becomes permanent
  branching.
