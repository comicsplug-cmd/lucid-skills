---
name: qa-testing
lucid: domain
description: |
  Test strategy and execution: unit, integration, end-to-end, exploratory, performance, security and accessibility testing; test data, doubles, flaky suites, and what to test at which level. Use when planning coverage, writing tests, or diagnosing a suite that is slow, flaky, or hollow. Not for: fixing the bug, pipeline design, or production monitoring.
agent_created: true
---

# QA Testing

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (11)

| Component | Principles | Knowledge |
|---|---|---|
| [Accessibility Testing](Accessibility Testing/Accessibility Testing.md) | 3 | 3 |
| [E2e](E2e/E2e.md) | 3 | 2 |
| [Exploratory](Exploratory/Exploratory.md) | 3 | 2 |
| [Flaky](Flaky/Flaky.md) | 3 | 2 |
| [Integration](Integration/Integration.md) | 3 | 2 |
| [Performance Testing](Performance Testing/Performance Testing.md) | 3 | 2 |
| [Security Testing](Security Testing/Security Testing.md) | 3 | 3 |
| [Strategy](Strategy/Strategy.md) | 3 | 2 |
| [Test Data](Test Data/Test Data.md) | 3 | 2 |
| [Test Doubles](Test Doubles/Test Doubles.md) | 3 | 2 |
| [Unit Tests](Unit Tests/Unit Tests.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
