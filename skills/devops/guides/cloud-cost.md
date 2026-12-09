---
id: cloud-cost
component: cost
domain: devops
summary: Attribute every line to a service and an owner, then track cost per unit of work rather than the total.
load_when: The cloud bill grew faster than traffic — "we doubled users and tripled the bill".
bends_when: the spend is egress — no tag attributes it, and the service that causes it is not the service that pays
sources: [lastweekinaws, k8s-docs]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A total that grows with traffic says nothing about efficiency.** Cost per request isolates a change in unit economics from a change in volume. → Report unit cost per request, tenant or build beside the total.

**A tag added after creation has no history to attach to.** The mapping from a resource to its owner exists at creation or lives only in memory. → Tag service, environment, owner and cost centre at creation.

**Reserved capacity is paid whether it is used or not.** In Kubernetes you pay for requests, so a request four times the p95 buys unused capacity. → Right-size from measured utilisation and sweep idle resources.

**The second-largest line is often not an instance.** Cross-zone traffic, egress and NAT appear in nobody's per-service bill. → Price the architecture, including data movement, not just compute.

**A budget that halts production is an outage with a finance label.** A hard stop converts a cost signal into customer impact. → Set budgets as alerts with an owner and review the top lines monthly.

## What good looks like

Spend is attributable to a service, a team and an environment, and the largest line is a decision someone owns and can change. Cost per request, per tenant or per build is tracked alongside the total.

## How to

1. Tag at creation: service, environment, owner, cost centre. Untagged spend cannot be attributed later, because the mapping only exists in someone's memory.
2. Report unit cost. A total that grows with traffic is not a problem; a cost per request that grows is, and the total hides it.
3. Right-size from measured utilisation. In Kubernetes you pay for requests, not for usage — a CPU request four times the p95 reserves capacity nobody uses.
4. Sweep for idle resources: unattached volumes, snapshots past retention, non-production clusters running overnight, load balancers with no healthy targets.
5. Price the architecture, not just the instances. Cross-zone traffic, egress and NAT gateways are frequently the second-largest line and invisible in a per-service bill.
6. Set budgets as alerts with an owner, not as hard stops. A budget that halts production converts a finance problem into an outage.
7. Review the top five lines monthly with the person who owns each. A review with no owner produces a report rather than a change.

## Worked example

```
service     monthly   per 1k requests   trend
api         $4,100    $0.41            flat
search      $2,800    $1.90            +40%   ← vector store grew
egress      $1,900    —                +60%   ← cross-zone calls
```

The second column invites a decision; the first one invites a shrug.

## Variations

- **Committed use discounts** trade flexibility for 30–60% and punish a workload that changes shape.
- **Spot or preemptible** capacity suits batch and stateless work with a checkpoint; it is not a discount on a database.
- **Serverless** has a different shape: near-zero at idle, and a cost that scales per invocation, so a retry loop is a billing event.
- **Chargeback** changes behaviour; **showback** changes nothing but the report. Choose deliberately.

## Where this bends

Assumes the spend is attributed. Egress is not, and the service that causes it is not the one that pays. `lastweekinaws`

## Signals you got it wrong

- Resources with no tags, and a bill that cannot be split by team.
- Requests set to 2 CPU "to be safe" on a service that uses 0.2.
- Development environments running through the weekend.
- Egress nobody measured until it became the second-largest line.
- A cost review that produces a spreadsheet and no change to any resource.
