---
id: rollout
component: rollout
domain: devops
summary: Release to a slice, watch one signal, and be able to undo it in seconds.
load_when: Deploying a change that could fail, or a rollback that took too long — "the deploy broke everything".
sources: [k8s-docs, sre-book]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## What good looks like

The new version takes a fraction of traffic, one metric decides whether it continues, and reverting is a
single action that takes seconds rather than a rebuild.

## How to

1. Pick the strategy from the risk, not from preference:

   | Strategy | Serves | Cost | Use when |
   |---|---|---|---|
   | Rolling | gradual replacement | two versions live briefly | stateless, backwards-compatible |
   | Blue/green | two full environments, instant switch | double infrastructure | cutover must be atomic |
   | Canary | a small traffic slice | needs traffic routing | the change is risky or hard to test |
   | Feature flag | one code path, dark | flag debt | the change is separable from the deploy |

2. Define the abort signal **before** the rollout: error rate, p99 latency, or a business metric, with a
   threshold and a window. A rollout with no stated abort condition is a rollout that continues by
   default.
3. Make the schema change and the code change separate deploys. Expand the schema first (see
   `domains/database/guides/migrations.md`), so old and new code both run against it.
4. Keep the previous artifact available. Rollback is redeploying a known digest, not rebuilding from a
   branch that has moved on.
5. Automate the rollback for the obvious case: a failed health check or a breached threshold reverts
   without waiting for a human.
6. Deploy behind a flag when the code is ready before the decision is. That separates "shipped" from
   "enabled" and removes the deadline pressure from the release.

## Worked example

```
canary 5%  →  observe 10 min  →  error_rate < 1% and p99 < 400ms?
   yes → 25% → 50% → 100%
   no  → revert to previous digest, page the on-call
```

Five percent of real traffic finds what staging cannot, and 5% of the blast radius is recoverable.

## Variations

- **Blue/green** when the two versions cannot coexist — a breaking protocol change, a singleton consumer.
  The cost is running both environments during the window.
- **Feature flags** for a change whose risk is behavioural rather than infrastructural. The deploy is
  safe; the flag is the risk, and it can be turned off per-tenant.
- **Rolling with `maxUnavailable: 0`** when capacity allows, so the new pods are ready before the old
  ones go. Slower, no capacity dip.
- **Database-first, code-second, cleanup-third** for anything touching persisted shape. Three deploys,
  each individually reversible.

## Signals you got it wrong

- A rollout with no abort threshold — it completed because nobody was watching.
- Rollback requires a rebuild — the previous artifact was not kept, or the branch moved.
- Errors only after 100% of traffic — the canary was too small, or the window too short.
- Two versions live for hours because a stateful consumer cannot handle both — that is a design
  constraint discovered at the worst moment.
- A flag enabled in production with no owner and no removal date — flag debt that becomes permanent
  branching.
