---
name: open-source
lucid: domain
description: |
  Open source as a practice: licensing choices and choosing a license, contributing and accepting contributions, governance and maintainer roles, releases, issue triage, community health, and maintainer sustainability. Use when publishing, contributing to, or maintaining a public repository. Not for: closed-source product management (product-management), API versioning (backend), or code review of a diff (code-review).
agent_created: true
---

# Open Source

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [Licensing](Licensing/Licensing.md) | 3 | 3 |
| [Contributing](Contributing/Contributing.md) | 3 | 2 |
| [Governance](Governance/Governance.md) | 3 | 2 |
| [Releases](Releases/Releases.md) | 3 | 2 |
| [Triage](Triage/Triage.md) | 3 | 2 |
| [Community](Community/Community.md) | 3 | 3 |
| [Sustainability](Sustainability/Sustainability.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where the standard community practice fits the project, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
