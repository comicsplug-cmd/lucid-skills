---
name: web
lucid: domain
description: |
  Browser-side implementation: rendering strategy, semantics, forms, hydration, client routing, state and data, storage, offline, performance, media, i18n, privacy, client security, accessibility and accessible interaction, resilience. Use when building or debugging what runs in the browser. Not for: visual design decisions, server API contracts, or native mobile apps.
agent_created: true
---

# Web

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (17)

| Component | Principles | Knowledge |
|---|---|---|
| [Accessibility](Accessibility/Accessibility.md) | 4 | 4 |
| [Behaviour](Behaviour/Behaviour.md) | 4 | 5 |
| [Client Resilience](Client Resilience/Client Resilience.md) | 4 | 4 |
| [Client Routing](Client Routing/Client Routing.md) | 4 | 5 |
| [Client Security](Client Security/Client Security.md) | 4 | 5 |
| [Form Semantics](Form Semantics/Form Semantics.md) | 4 | 4 |
| [Hydration](Hydration/Hydration.md) | 4 | 3 |
| [I18n](I18n/I18n.md) | 4 | 3 |
| [Media](Media/Media.md) | 4 | 5 |
| [Offline](Offline/Offline.md) | 4 | 4 |
| [Performance](Performance/Performance.md) | 5 | 6 |
| [Presentation](Presentation/Presentation.md) | 4 | 4 |
| [Privacy](Privacy/Privacy.md) | 4 | 4 |
| [Rendering Strategy](Rendering Strategy/Rendering Strategy.md) | 4 | 5 |
| [Semantics](Semantics/Semantics.md) | 4 | 4 |
| [State and Data](State and Data/State and Data.md) | 4 | 3 |
| [Storage](Storage/Storage.md) | 4 | 4 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
