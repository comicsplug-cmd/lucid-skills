---
type: principle
priority: consult
---

# Default

**The average structure for a unit of code is the first structure that comes to mind, and it is not the structure this case needs until the case says so.**

The first structure that comes to mind is the average of every similar unit already seen, and it feels right because it is familiar. Name that default in one line before writing. Then name its well-known opposite — the reflexive refusal of every standard shape, patterns banned on principle, novelty for its own sake — and refuse both unless the case truly asks for one. The opposite is a default too: it could belong to any project, and it fails the same way. Move instead to a third answer that comes from a fact of this case — its callers, its rate of change, its failure cost, the odd detail only this unit has. In this domain the loop is a `consult`: it binds where a choice is genuinely open, and where the standard structure is correct — the library call, the obvious loop — it passes silently. Forcing novelty there is its own default. A unit whose reason can be said in one sentence from this project is the goal; a unit that could belong anywhere is the average answer wearing this project's clothes. Before showing the work, ask: could this be the answer to a different project? Is this what I would write without looking at the case? Can I say why it fits here in one sentence? If the third answer is no, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Structure and Decomposition](Structure and Decomposition/Structure and Decomposition.md) | One function that grows until it does everything | One task per unit, named; inputs in, result out
| [Naming](Naming/Naming.md) | data, temp, handle_thing, single letters everywhere | Names state their use; size follows scope
| [State and Mutation](State and Mutation/State and Mutation.md) | Values written from wherever; copies of one fact scattered | One owner, one storage place; copies derived
| [Control Flow](Control Flow/Control Flow.md) | Nesting deepens until the main path hides | Decisions explicit; main path reads top to bottom
| [Failure Handling](Failure Handling/Failure Handling.md) | Broad handlers, failures swallowed, cleanup on the happy path only | Specific handling; failures returned or propagated; cleanup always
| [Types and Data Modeling](Types and Data Modeling/Types and Data Modeling.md) | Strings and booleans carry every concept and combination | Cases enumerated in the type; illegal states unwritable
| [Abstraction](Abstraction/Abstraction.md) | A framework of helpers built for uses that never arrive | Concrete first; abstract after the third use
| [Debugging](Debugging/Debugging.md) | Random changes until the symptom moves | Reproduce, shrink, inspect state at the failure
| [Refactoring](Refactoring/Refactoring.md) | Structure and behavior changing together, in place | Small behavior-preserving steps, working throughout

| [Complexity](Complexity/Complexity.md) | Optimising constants and hoping | Growth class chosen first, constants second |
→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its well-known opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Programming](SKILL.md).
