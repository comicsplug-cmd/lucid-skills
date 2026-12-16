---
name: architecture
lucid: domain
agent_created: true
description: |
  System shape: module and service boundaries, contracts, data ownership, integration style, consistency models, scaling, multi-tenancy, failure modes, evolution, ADRs and diagrams. MANDATORY: consult before deciding where a boundary goes, how services talk, who owns data, or how a system changes safely. Trigger immediately for: bounded contexts and shared databases, ADRs and supersession, consumer-driven contracts and tolerant readers, consistency levels and idempotent consumers, reporting copies and drift, C4 diagrams, parallel change and strangler migration, fitness functions, bulkheads and circuit breakers, tenant isolation and noisy neighbours, capacity and queue backlogs. DO NOT trigger for: code-level patterns (programming), deployment mechanics (devops), API wire details (backend), query and schema tuning (database).
---

architecture | laws per component | guide lookup: lucid guide show architecture/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
ADR: Decision Record, Status Field, Supersession, Dated Decision, Selection Rationale
Boundaries: Seam, Enforcement, Shared Writer, Proof by Replacement, Mirroring Cost, End-to-End Ownership
Consistency Models: CAP Tradeoff, Consistency Scope, Duplicate Delivery, Self-Sequencing, Measured Convergence, Committed Publish
Contracts: Tolerant Reader, Stated Failure, Compatibility Rule, Presence Rule, Contract Test
Data Ownership: Single Writer, Derived Total, Cross-Join Cost, Stated Lag, Drift Detection
Diagrams: One Question Per Diagram, Boundary First, Label Every Edge, Versioned Diagram, Model the Tool
Evolution: Reversibility, Independent Rollback, Cutover Plan, End Date, Tested Property
Failure Modes: Distributed Fallacies, Slow Failure, Shared Pool, Abort Condition, Graceful Degradation, Late Breaker
Integration Style: Caller Need, Shared Database Ban, Chain Cost, Unknown Fields, Owner Decides
Multi Tenancy: Tenant Key, Filter Forgotten, Noisy Tenant, Isolation Cost, Tenant Test
Scaling: Unit Economics, Capacity Model, Right Resource, Cheap Levers, Negative Scaling

GUIDES
adr/record-what-was-decided = Record decisions with status, rationale and dates
boundaries/own-every-flow-end-to-end = Own each flow end to end and guard its boundary
consistency-models/name-the-guarantee-per-operation = Name the guarantee per operation and dedupe consumers
contracts/tolerant-reader-with-tested-contract = Tolerant readers with a tested compatibility contract
data-ownership/one-writer-and-a-detected-copy = One writer per fact and a drift-checked copy
diagrams/one-question-per-diagram = One question per diagram, boundary first, edges labelled
evolution/stage-every-migration = Stage migrations with independent rollback and an end date
failure-modes/timeout-degrade-and-open-the-breaker = Design for unreliable networks and fail fast
integration-style/choose-by-caller-need = Choose integration by the caller's need and cost the chain
multi-tenancy/tenant-key-filter-and-test = Carry the tenant key, filter and test every path
scaling/model-capacity-before-buying = Model capacity and scale the measured limit

PAYLOADS
lucid laws architecture/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show architecture/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
