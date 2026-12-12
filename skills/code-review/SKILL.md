---
name: code-review
lucid: domain
description: |
  Reviewing a change: what to read first, how to scope a review, sizing a diff, spotting risky changes, reviewing tests, writing feedback, and preparing a change to be reviewed. Use when reviewing a pull request or preparing one. Not for: writing the feature, CI configuration, or the architecture decisions that precede the diff.
agent_created: true
---

# Code Review

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [Author](Author/Author.md) | 3 | 2 |
| [Feedback](Feedback/Feedback.md) | 3 | 2 |
| [Reading](Reading/Reading.md) | 3 | 2 |
| [Risky Changes](Risky Changes/Risky Changes.md) | 3 | 2 |
| [Scope](Scope/Scope.md) | 3 | 2 |
| [Size](Size/Size.md) | 4 | 3 |
| [Test Review](Test Review/Test Review.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
