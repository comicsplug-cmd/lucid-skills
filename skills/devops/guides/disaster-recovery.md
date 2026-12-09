---
id: disaster-recovery
component: recovery
domain: devops
summary: Set recovery targets from the business, then rehearse the restore until the measured time matches them.
load_when: Planning for a region or cluster loss — "what happens if the whole thing goes away".
bends_when: the failure is a logical corruption — replicas carry it, and only a backup older than the corruption helps
sources: [sre-book, k8s-docs]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Targets come from the business, not from what is easy to build.** Recovery time and data loss are statements of what the product may lose, and every strategy choice follows from them. → Agree both numbers first and pick the cheapest strategy that meets them.

**An unmeasured recovery time is a claim, not a capability.** Restoring on real data volume takes longer than an estimate, and the gap grows as the database grows. → Rehearse the whole path quarterly and publish the measured time.

**Replication copies corruption as faithfully as it copies data.** Every replica of a logically corrupted database holds the same wrong rows, so failover cannot repair it. → Keep a backup older than the corruption and make backup and restore the floor of the plan.

**The recovery path must survive the failure it recovers from.** Credentials and runbooks stored inside the failed cluster or region disappear with it. → Keep separate credentials and a copy of the runbook outside the affected system.

**Failover is half a recovery.** Writes accepted on the old side after the switch need a decision about which side wins. → Define fail-back and reconciliation as part of the same runbook.

## What good looks like

Recovery time and data loss are numbers the business agreed to, and a rehearsal has measured both. The runbook names the steps, the owner and the decision point at which recovery starts costing more than it is worth.

## How to

1. Set the two targets from the business: how long the product may be down, and how much data may be lost. Everything below follows from them, and neither is an engineering preference.
2. Match the strategy to the target. Warm standby for minutes, pilot light for an hour, backup and restore for a day — each is a cost, and the cheapest one that meets the number wins.
3. Rehearse the whole path: declare, fail over, verify, communicate, fail back. A rehearsal that stops at "the replica promoted" has tested a third of the recovery.
4. Time the rehearsal. The measured RTO on real data volume is the only RTO; the estimated one grows quietly as the database grows.
5. Write the runbook with the commands, the expected output and the person who decides. Recovery under pressure is not the moment to rediscover the procedure.
6. Keep the recovery path independent: separate credentials, separate region, and a copy of the runbook that does not live only in the cluster that is down.
7. Define the fail-back and the data reconciliation after it — a failover that loses writes needs a decision about which side wins.

## Worked example

```
targets   RTO 1h   RPO 5m
strategy  warm standby in a second region, async replication
rehearsal quarterly, timed, last measured 38m
```

The third line is what turns the first two into a claim you can defend.

## Variations

- **Multi-region active-active** reduces RTO to near zero and moves the hard problem to conflict resolution and data residency.
- **Backup and restore** is the only strategy that survives a logical corruption replicated everywhere; it is slow and it is the floor.
- **Kubernetes cluster loss** needs the manifests, the secrets and the persistent volumes restored in that order, from outside the cluster.
- **Vendor-level failure** (an account suspension, a regional control-plane outage) is a scenario worth writing down separately.

## Where this bends

Assumes the failure is physical. A logical corruption is carried by every replica, and only a backup older than it helps. `sre-book`

## Signals you got it wrong

- An RTO that has never been measured, quoted to the board as a fact.
- A standby in the same region as the primary.
- A runbook stored in the wiki of the system that is down.
- Failover rehearsed, fail-back never considered.
- Backup retention shorter than the time it takes to notice a silent corruption.
