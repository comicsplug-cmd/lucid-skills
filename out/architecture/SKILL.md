---
name: architecture
lucid: domain
agent_created: true
description: |
  Architecture: decision records, boundaries, consistency models, contracts, data ownership, diagrams, evolution, failure modes, integration style, multi-tenancy and scaling. MANDATORY: consult before a shared database, a blocking sync dependency, or a contract without failure behaviour. Trigger immediately for: ADR status and supersession, boundary enforcement, CAP tradeoffs, per-operation consistency, event ordering, contract compatibility, versioned diagrams, reversibility, circuit breakers, bulkheads, abort conditions, tenant isolation, per-tenant rate limits, scaling levers, contention. DO NOT trigger for: framework choice (backend), component writing (ui), domain modelling (product-management).
---

architecture | laws per component | guide lookup: lucid guide show architecture/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
ADR: Decision Record, Status Field, Supersession, Dated Decision
Boundaries: Seam, Enforcement, Shared Writer, Proof by Replacement, End-to-End Ownership
Consistency Models: CAP Tradeoff, Consistency Scope, Duplicate Delivery, Self-Sequencing, Measured Convergence, Committed Publish
Contracts: Tolerant Reader, Stated Failure, Compatibility Rule, Presence Rule, Contract Test
Data Ownership: Single Writer, Derived Total, Cross-Join Cost, Stated Lag, Drift Detection
Diagrams: One Question Per Diagram, Boundary First, Label Every Edge, Versioned Diagram, Model the Tool
Evolution: Reversibility, Independent Rollback, Cutover Plan, Tested Property
Failure Modes: Distributed Fallacies, Slow Failure, Shared Pool, Abort Condition, Graceful Degradation, Late Breaker
Integration Style: Caller Need, Shared Database Ban, Chain Cost, Unknown Fields, Owner Decides
Multi Tenancy: Tenant Key, Filter Forgotten, Noisy Tenant, Isolation Cost, Tenant Test
Scaling: Unit Economics, Capacity Model, Right Resource, Cheap Levers, Negative Scaling

GUIDES
adr/record-decisions-with-status-and-supersession = Record decisions with status, date, rationale and supersession
boundaries/enforce-direction-with-lint-or-test = Enforce boundary direction with lint, test or build rule
consistency-models/choose-two-before-a-partition-chooses = Choose two guarantees before a partition chooses for you
contracts/state-failure-and-tolerate-additive-change = State failure behaviour and tolerate additive change
data-ownership/one-writer-per-fact = One writer per fact; derived totals live with their inputs
diagrams/one-question-per-diagram = One question per diagram, boundary first, every edge labeled
evolution/reversible-and-independently-rollbackable = Choose reversible paths; roll back schema and code independently
failure-modes/bound-each-network-call = Bound every network call; isolate slow dependencies; fail fast
integration-style/caller-needs-sync-not-chains = Choose sync or async by caller need; ban shared databases; shorten chains
multi-tenancy/tenant-in-every-key = Tenant in every key, filter below the app, per-tenant limits
scaling/name-the-bottleneck-before-adding-capacity = Name the saturated resource; try cheap levers first; watch negative scaling

PAYLOADS
lucid laws architecture/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show architecture/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
