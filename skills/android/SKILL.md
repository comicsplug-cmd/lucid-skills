---
name: android
lucid: domain
description: |
  Native Android work: lifecycle, state and recomposition, navigation graphs, permissions, notifications, background execution, persistence, networking, app size, testing, accessibility, app security, platform behaviour. Use when building or debugging an Android app in Kotlin or Compose. Not for: iOS, cross-platform frameworks, or the services the app calls.
agent_created: true
---

# Android

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (14)

| Component | Principles | Knowledge |
|---|---|---|
| [Android Accessibility](Android Accessibility/Android Accessibility.md) | 5 | 2 |
| [Android Testing](Android Testing/Android Testing.md) | 5 | 4 |
| [App Security](App Security/App Security.md) | 5 | 2 |
| [App Size](App Size/App Size.md) | 5 | 4 |
| [Background](Background/Background.md) | 5 | 4 |
| [Lifecycle](Lifecycle/Lifecycle.md) | 5 | 4 |
| [Nav Graph](Nav Graph/Nav Graph.md) | 5 | 4 |
| [Networking](Networking/Networking.md) | 5 | 4 |
| [Notifications](Notifications/Notifications.md) | 5 | 4 |
| [Permissions](Permissions/Permissions.md) | 5 | 4 |
| [Persistence](Persistence/Persistence.md) | 5 | 3 |
| [Platform](Platform/Platform.md) | 5 | 3 |
| [Recomposition](Recomposition/Recomposition.md) | 6 | 5 |
| [State](State/State.md) | 5 | 3 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
