---
name: rust
lucid: domain
description: |
  Rust programming: ownership and mutability, borrowing and references, lifetimes, traits and generics, enums and pattern matching, Result-based error handling, and safe concurrency with threads. Use when writing Rust code, when the borrow checker rejects a design, or when choosing between ownership, borrowing, and cloning. Not for: language-agnostic code structure (programming), HTTP error contracts (backend), or async runtime internals.
agent_created: true
---

# Rust

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [Ownership](Ownership/Ownership.md) | 4 | 3 |
| [Borrowing](Borrowing/Borrowing.md) | 3 | 2 |
| [Lifetimes](Lifetimes/Lifetimes.md) | 3 | 2 |
| [Traits and Generics](Traits and Generics/Traits and Generics.md) | 3 | 2 |
| [Enums and Matching](Enums and Matching/Enums and Matching.md) | 3 | 2 |
| [Errors](Errors/Errors.md) | 3 | 2 |
| [Concurrency](Concurrency/Concurrency.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where the idiomatic Rust structure already fits, fighting the checker gives way to reshaping the design, silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
