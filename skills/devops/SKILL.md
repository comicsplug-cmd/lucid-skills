---
name: devops
lucid: domain
description: |
  Running software: containers, infrastructure as code, configuration, pipelines, rollout and rollback, monitoring, incident response, disaster recovery, cloud cost. Use when deploying, operating, or recovering a service, or when a pipeline or environment misbehaves. Not for: application code, database schema, or system boundaries.
agent_created: true
---

# DevOps

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (9)

| Component | Principles | Knowledge |
|---|---|---|
| [Cloud Cost](Cloud Cost/Cloud Cost.md) | 5 | 2 |
| [Config](Config/Config.md) | 5 | 2 |
| [Containers](Containers/Containers.md) | 5 | 3 |
| [Disaster Recovery](Disaster Recovery/Disaster Recovery.md) | 5 | 2 |
| [Iac](Iac/Iac.md) | 5 | 3 |
| [Incident Response](Incident Response/Incident Response.md) | 5 | 1 |
| [Monitoring](Monitoring/Monitoring.md) | 5 | 2 |
| [Pipelines](Pipelines/Pipelines.md) | 5 | 2 |
| [Rollout](Rollout/Rollout.md) | 5 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
