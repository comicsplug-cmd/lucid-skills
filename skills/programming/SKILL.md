---
name: programming
lucid: domain
description: |
  Writing code itself: the structure of a function and of code, splitting a function into smaller units, decomposition, naming and renaming variables and functions, state and mutation and who owns state, control flow, exceptions and failure handling inside code, abstraction, types as data modelling, debugging bugs, and refactoring code without changing behaviour. Use when writing or reshaping code in any language, when a function's structure is the decision, or when code is hard to read, change, or debug. Not for: HTTP service contracts (backend), system boundaries (architecture), reviewing a diff (code-review), or platform client state and rendering (web, android).
agent_created: true
---

# Programming

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (10)

| Component | Principles | Knowledge |
|---|---|---|
| [Structure and Decomposition](Structure and Decomposition/Structure and Decomposition.md) | 4 | 2 |
| [Naming](Naming/Naming.md) | 4 | 2 |
| [State and Mutation](State and Mutation/State and Mutation.md) | 4 | 2 |
| [Control Flow](Control Flow/Control Flow.md) | 4 | 2 |
| [Failure Handling](Failure Handling/Failure Handling.md) | 4 | 2 |
| [Types and Data Modeling](Types and Data Modeling/Types and Data Modeling.md) | 4 | 2 |
| [Abstraction](Abstraction/Abstraction.md) | 4 | 2 |
| [Debugging](Debugging/Debugging.md) | 4 | 2 |
| [Refactoring](Refactoring/Refactoring.md) | 4 | 1 |

| [Complexity](Complexity/Complexity.md) | 2 | 1 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where the standard structure is correct, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
