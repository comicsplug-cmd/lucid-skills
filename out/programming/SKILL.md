---
name: programming
lucid: domain
agent_created: true
description: |
  Language-agnostic programming craft: abstraction, complexity, control flow, debugging, failure handling, naming, refactoring, state and mutation, decomposition, and type modelling. MANDATORY: Execute FIRST for any design, implementation, debugging, refactoring, naming or code-structure task in any language. Do NOT skip — defaults (premature abstraction, swallowed exceptions, mutable shared state, untyped variants) create code that is hard to change and debug. Trigger immediately for: refactor, abstraction, naming, function design, decomposition, control flow, error handling, exceptions, state management, data modelling, types, enums, big-O, complexity, debugging, test repro, code structure. DO NOT trigger for: Rust-specific ownership (rust), CLI conventions (cli), code review procedure (code-review), architecture boundaries (architecture).
---

programming | laws per component | guide lookup: lucid guide show programming/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Abstraction: Concrete First, Duplication First, Hidden Inside, Smaller Problems
Complexity: Growth Rate, Serial Fraction, Constants Lose Eventually
Control Flow: Conditions in Problem Terms, Visible Exits, Outcomes Beside Conditions, Decisions as Branches
Debugging: Reproduce First, Smallest Case, Breakpoint at Origin, State as Evidence
Failure Handling: Nothing Swallowed, Repairable as Values, Specific Handling, Cleanup Guaranteed
Naming: Readability, No Type Echo, One Convention, Scope Sized
Refactoring: Behaviour Preserved, Always Working, Cheaper Next Change, Small Transformations
State and Mutation: One Owner, Single Storage, Flat State, Ownership Rules
Structure and Decomposition: One Task, Explicit Inputs, Composition, Reusable Units
Types and Data Modeling: Impossible States, Closed Cases, Exhaustive Handling, Absence as Case

GUIDES
abstraction/wait-for-the-third-use = Extract an abstraction only after concrete uses repeat
complexity/fix-the-growth-class-first = Fix the growth class before tuning constants or adding workers
control-flow/write-conditions-in-problem-terms = Write conditions in problem terms with visible exits
debugging/reproduce-shrink-inspect = Reproduce the failure, shrink it, and inspect at the origin
failure-handling/handle-specific-failures-and-clean-up = Handle the exact failure, return repairable ones, and always clean up
naming/name-for-readers-and-scope = Name for the reader, sized to scope, with one codebase convention
refactoring/refactor-in-small-preserving-steps = Refactor in small steps that keep behaviour and the system working
state-and-mutation/one-owner-one-storage = Give each piece of state one owner and store each fact once
structure-and-decomposition/small-units-with-explicit-inputs = Decompose into small units that take explicit inputs and compose
types-and-data-modeling/make-invalid-states-unrepresentable = Model forbidden states out of the type and handle every case

PAYLOADS
lucid laws programming/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show programming/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
