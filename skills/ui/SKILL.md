---
name: ui
lucid: domain
description: |
  Visual design of a screen: hierarchy, typography and type scale, colour and contrast, spacing, grid, layout, components and their states, iconography, data display, motion, theming, design tokens, dark mode. Use before choosing how something looks, or before answering from memory. Not for: user flows and research, accessibility conformance audit, or front-end rendering.
agent_created: true
---

# UI

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (12)

| Component | Principles | Knowledge |
|---|---|---|
| [Colour](Colour/Colour.md) | 5 | 4 |
| [Colour Theory](Colour Theory/Colour Theory.md) | 6 | 5 |
| [Components](Components/Components.md) | 5 | 5 |
| [Data Display](Data Display/Data Display.md) | 5 | 3 |
| [Design Systems](Design Systems/Design Systems.md) | 5 | 3 |
| [Iconography](Iconography/Iconography.md) | 5 | 4 |
| [Layout](Layout/Layout.md) | 5 | 3 |
| [Motion](Motion/Motion.md) | 5 | 2 |
| [Spacing](Spacing/Spacing.md) | 5 | 3 |
| [Theming](Theming/Theming.md) | 5 | 3 |
| [Typography](Typography/Typography.md) | 5 | 3 |
| [Visual Hierarchy](Visual Hierarchy/Visual Hierarchy.md) | 5 | 4 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: must-follow`. It is the only core principle in this domain and governs how the principles below are used: name the default, refuse it and its well-known opposite, and move toward a fact of this case.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
