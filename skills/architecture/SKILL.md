---
name: architecture
lucid: domain
description: |
  System shape: module and service boundaries, contracts, data ownership, integration style, consistency models, scaling, multi-tenancy, failure modes, evolution, ADRs, diagrams. Use when deciding where a boundary goes, how services talk, who owns data, or how a system changes safely. Not for: code-level patterns, deployment mechanics, or API wire details.
agent_created: true
---

# Architecture

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (11)

| Component | Principles | Knowledge |
|---|---|---|
| [ADR](ADR/ADR.md) | 5 | 2 |
| [Boundaries](Boundaries/Boundaries.md) | 7 | 6 |
| [Consistency Models](Consistency Models/Consistency Models.md) | 6 | 4 |
| [Contracts](Contracts/Contracts.md) | 5 | 3 |
| [Data Ownership](Data Ownership/Data Ownership.md) | 5 | 2 |
| [Diagrams](Diagrams/Diagrams.md) | 5 | 2 |
| [Evolution](Evolution/Evolution.md) | 5 | 2 |
| [Failure Modes](Failure Modes/Failure Modes.md) | 6 | 3 |
| [Integration Style](Integration Style/Integration Style.md) | 5 | 2 |
| [Multi Tenancy](Multi Tenancy/Multi Tenancy.md) | 5 | 2 |
| [Scaling](Scaling/Scaling.md) | 5 | 3 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
