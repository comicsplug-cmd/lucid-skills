# Quality Attributes and Trade-offs

## A design that optimises everything optimises nothing

Every architectural decision buys one attribute at the cost of another. A design document that claims
improvements without naming the cost is a sales pitch, not a design.

## The attributes worth naming

| Attribute | Concrete measure | Typical cost |
|---|---|---|
| Performance | p50/p95/p99 latency, throughput at a load | Caching complexity, staleness |
| Availability | Uptime, error budget, MTTR | Redundancy cost, consistency |
| Scalability | Cost per 1k requests as load rises | Coordination, partitioning complexity |
| Consistency | Staleness window, read-your-writes | Latency, availability |
| Security | Threat coverage, blast radius | Friction, key management |
| Operability | Deploy frequency, rollback time | Investment in tooling |
| Evolvability | Time to change a behaviour safely | Indirection, abstraction cost |
| Cost | Monthly spend at expected load | Performance or resilience headroom |

Name two or three. Everything else is "as before".

## Scenarios, not adjectives

"Highly available" cannot be tested. A scenario can.

```
Stimulus:   one availability zone fails at 14:00 on a weekday
Response:   requests continue, p99 latency < 1.5× baseline
Measure:    error rate < 0.1%, no manual intervention
Budget:     5 minutes of degraded performance tolerated
```

Write one scenario per named attribute. If you cannot write the measure, the attribute is aspirational.

## Tactics and what they cost

| Tactic | Buys | Costs |
|---|---|---|
| Cache | Latency, read throughput | Staleness, invalidation bugs |
| Replicate | Availability, read scale | Consistency window, cost |
| Queue / async | Decoupling, burst absorption | Complexity, eventual consistency, duplicate delivery |
| Shard | Write scale | Cross-shard queries, rebalancing |
| Idempotency keys | Safe retries | Storage, key lifecycle |
| Circuit breaker | Failure isolation | Tuning, false positives |
| Read model / CQRS | Query performance | Two models to keep coherent |
| Bulkhead | Blast-radius limits | Under-utilised capacity |
| Versioned contract | Independent deploys | Compatibility surface to maintain |

Each tactic is a debt with an interest rate. State which one you are taking on and who pays.

## Trade-off table

The artifact that ends an architecture argument:

| Option | Performance | Consistency | Operability | Cost | Verdict |
|---|---|---|---|---|---|
| A: single Postgres, read replica | p99 120ms | Strong on primary | Simple | Low | **Chosen** |
| B: Postgres + Redis cache | p99 40ms | Stale ≤ 5s | Two stores to operate | Medium | Rejected: staleness breaks invoice view |
| C: Event-sourced projection | p99 60ms | Eventual | High complexity | High | Rejected: team has no experience |

The rejected rows matter more than the chosen one. Without them, the decision is re-litigated in three
months by someone who was not there.

## Cost of the quality

Ask what the attribute costs to *hold*, not just to build.

| Question | Why |
|---|---|
| Who is on call for this at 3am? | Availability claims imply staffing |
| What does this cost at 10× load? | Scalability claims imply a bill |
| How long does a schema change take now? | Evolvability claims imply migration cost |
| What breaks first under load? | Names the real constraint |

## The one-page record

```markdown
### Quality attributes — [system]
1. [Attribute] — scenario, measure, target, current baseline
2. [Attribute] — …
Sacrificed: [attribute] — accepted because [reason]
Constraint that would change this: [what would force a redesign]
Owner: [agent]
```
