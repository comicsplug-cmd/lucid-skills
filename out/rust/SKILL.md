---
name: rust
lucid: domain
agent_created: true
description: |
  Rust programming: ownership, borrowing, lifetimes, traits and generics, enums and pattern matching, Result-based error handling, concurrency. MANDATORY: Execute FIRST for any Rust code — writing, reviewing, or debugging Rust, or when the borrow checker rejects a design. Do NOT skip — Rust's ownership rules decide the shape of the code, and generic advice from other languages produces clones, Rc<RefCell<…>>, or unwraps. Trigger immediately for: borrow checker, lifetime error, cannot borrow as mutable, move occurs because, clone, ownership, Rc, Arc, RefCell, Mutex, trait bound, generic, where clause, enum, match, Option, Result, ?, unwrap, expect, error type, thiserror, anyhow, thread, spawn, Send, Sync, channel. DO NOT trigger for: language-agnostic code structure (programming), HTTP API contracts (backend), CLI argument parsing (cli), build tooling or CI (devops).
---

rust | laws per component | guide lookup: lucid guide show rust/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Ownership: Immutable by Default, One Owner, RAII, Shadowing Transforms
Borrowing: Borrow Before Clone, One Mutable Reference, References Stay Valid
Lifetimes: Inferred by Default, Scope of Validity, Lifetimes Ensure Validity
Traits and Generics: Bounds Match Use, Restricted Parameters, Shared Behavior
Enums and Matching: Absence Encoded, Exhaustive Matching, One Variant
Errors: Two Variants Handled, Interpretable Failures, Repairable Returns
Concurrency: Independent Parts, Immutability Enables Safety, Spawned Closures

PAYLOADS
lucid laws rust/<Component>  ->  Name | law: ... | why: ... | do: ... | break: ... | guides: ... | src: ...
lucid guide show rust/<id>   ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids

GUIDES
ownership/borrow-or-clone = Borrow before you clone [Borrow Before Clone, One Owner, One Mutable Reference, Immutable by Default]
errors/result-and-question-mark = Return Result and propagate with ? [Two Variants Handled, Interpretable Failures, Repairable Returns]
enums-and-matching/make-illegal-states-unrepresentable = Make illegal states unrepresentable [One Variant, Exhaustive Matching, Absence Encoded]
