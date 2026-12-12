---
type: principle
priority: consult
---

# Default

**The average Rust program fights the borrow checker until it compiles, then stops learning from it.**

The first Rust program that comes to mind is written as if it were another language: mutable everything, clones wherever the checker complains, unwrap at every edge, and the borrow checker treated as an obstructive referee rather than a design reviewer. Name that default in one line before writing. Then name its well-known opposite — the maximally clever functional style, combinators stacked on combinators, ownership contortions no reader can follow — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any program, and it fails the same way. Move instead to a third answer from a fact of this case: who owns this value, how long must this reference live, what does this caller do when it fails. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where the idiomatic structure already fits it passes silently. A program whose ownership tells the story of its data is the goal; a program that merely compiles is the default wearing new clothes. Before showing the work, ask: could this be the answer to a different program? Is this fighting the checker again? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Ownership](Ownership/Ownership.md) | Mutable everything, clones to appease the compiler | Immutable by default; one owner; shadow to transform
| [Borrowing](Borrowing/Borrowing.md) | Clone on every complaint from the borrow checker | One mutable or many immutable references, always valid
| [Lifetimes](Lifetimes/Lifetimes.md) | Cloning to silence lifetime errors | Lifetimes state validity scopes; inference first
| [Traits and Generics](Traits and Generics/Traits and Generics.md) | Concrete types everywhere, or bounds wider than the behaviour used | Traits define shared behaviour; bounds match use
| [Enums and Matching](Enums and Matching/Enums and Matching.md) | Booleans and sentinel nulls for every case | Variants encode cases; Option encodes absence
| [Errors](Errors/Errors.md) | unwrap at every edge, panic as control flow | Result returns repairable failure to its caller
| [Concurrency](Concurrency/Concurrency.md) | Shared mutable state guarded by hope | Independent threads; immutability makes sharing safe

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Rust](SKILL.md).
