---
name: reverse-engineering
lucid: domain
description: |
  Analysing an unknown binary or artifact: framing the question, decomposing the target, recovering and routing tools, capturing evidence, cross-checking findings, auditing coverage, final verification. Use when the task is to establish what an opaque program does. Not for: malware response policy, security review of your own source, or exploit development.
agent_created: true
---

# Reverse Engineering

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (9)

| Component | Principles | Knowledge |
|---|---|---|
| [Coverage Audit](Coverage Audit/Coverage Audit.md) | 0 | 5 |
| [Cross Checking](Cross Checking/Cross Checking.md) | 0 | 5 |
| [Evidence Capture](Evidence Capture/Evidence Capture.md) | 0 | 5 |
| [Final Check](Final Check/Final Check.md) | 0 | 5 |
| [Question Framing](Question Framing/Question Framing.md) | 0 | 4 |
| [Target Decomposition](Target Decomposition/Target Decomposition.md) | 0 | 5 |
| [Tool Recovery](Tool Recovery/Tool Recovery.md) | 0 | 5 |
| [Tool Routing](Tool Routing/Tool Routing.md) | 0 | 6 |
| [Tool Use Discipline](Tool Use Discipline/Tool Use Discipline.md) | 0 | 4 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: inspiration`. It is the only core principle in this domain and governs how the principles below are used: take it as inspiration for framing only; the principles below are floors it never overrides.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
