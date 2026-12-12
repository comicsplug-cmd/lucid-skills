---
name: technical-documentation
lucid: domain
description: |
  Documentation as a product: structure, tutorials, reference, release notes, forms, style, maintenance, and testing that the docs work. Use when writing or reorganising documentation, or when docs have drifted from the software. Not for: marketing copy, API implementation, or support replies.
agent_created: true
---

# Technical Documentation

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (8)

| Component | Principles | Knowledge |
|---|---|---|
| [Docs Testing](Docs Testing/Docs Testing.md) | 4 | 3 |
| [Forms](Forms/Forms.md) | 4 | 2 |
| [Maintenance](Maintenance/Maintenance.md) | 4 | 2 |
| [Reference](Reference/Reference.md) | 4 | 2 |
| [Release Notes](Release Notes/Release Notes.md) | 4 | 4 |
| [Structure](Structure/Structure.md) | 4 | 2 |
| [Style](Style/Style.md) | 4 | 4 |
| [Tutorials](Tutorials/Tutorials.md) | 4 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: must-follow`. It is the only core principle in this domain and governs how the principles below are used: name the default, refuse it and its well-known opposite, and move toward a fact of this case.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
