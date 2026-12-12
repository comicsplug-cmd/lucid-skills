---
name: analytics
lucid: domain
description: |
  Specifies how product behaviour is measured: event tracking, measurement plans, attribution, experimentation and A/B tests, data quality, modelling, reporting, consent. Use when defining metrics, instrumenting events, designing an experiment, or explaining a number that looks wrong. Not for: dashboard visual design, ad-platform conversion tracking, or pricing strategy.
agent_created: true
---

# Analytics

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (8)

| Component | Principles | Knowledge |
|---|---|---|
| [Attribution](Attribution/Attribution.md) | 5 | 2 |
| [Consent](Consent/Consent.md) | 5 | 2 |
| [Data Quality](Data Quality/Data Quality.md) | 5 | 3 |
| [Event Tracking](Event Tracking/Event Tracking.md) | 5 | 3 |
| [Experimentation](Experimentation/Experimentation.md) | 5 | 2 |
| [Measurement Plan](Measurement Plan/Measurement Plan.md) | 5 | 2 |
| [Modelling](Modelling/Modelling.md) | 5 | 3 |
| [Reporting](Reporting/Reporting.md) | 5 | 3 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
