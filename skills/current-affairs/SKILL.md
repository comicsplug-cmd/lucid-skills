---
name: current-affairs
lucid: domain
description: |
  Validating that existing skill content is still true: sweeping for drift, verifying claims against current sources, checking internal consistency, accepting or rejecting a proposed change. Use when auditing material for accuracy or relevance, or when a change to a skill must be approved. Not for: writing new domain content, or fact-checking a draft from scratch.
agent_created: true
---

# Current Affairs

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (6)

| Component | Principles | Knowledge |
|---|---|---|
| [Acceptance](Acceptance/Acceptance.md) | 3 | 2 |
| [Consistency](Consistency/Consistency.md) | 0 | 1 |
| [Drift](Drift/Drift.md) | 3 | 4 |
| [Proposal](Proposal/Proposal.md) | 3 | 3 |
| [Sweep](Sweep/Sweep.md) | 3 | 4 |
| [Verify](Verify/Verify.md) | 3 | 3 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: inspiration`. It is the only core principle in this domain and governs how the principles below are used: take it as inspiration for framing only; the principles below are floors it never overrides.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
