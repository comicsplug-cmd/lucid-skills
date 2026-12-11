---
type: principle
priority: consult
---

# Default

**The default answer is the average answer, and the average answer is not shipped.**

The first answer that comes to mind is the average of everything already made in this craft, and it feels right because it is familiar. Name that default in one line before acting. Then name its well-known opposite: that is the second answer, and it is a default too. Refuse both unless the case truly asks for one, and move instead to a third answer that comes from a fact of this case — its project, audience, constraints or odd details. A choice that could only belong here is the goal; a choice that could belong anywhere is the default wearing new clothes. Do not swap one cliche for its opposite, and do not treat the escape as a habit: if the move you are making is the move you made last time, it is a default now. This loop governs only choices left open. Where no choice is open, or the user asked for the plain standard version, it passes silently. In this domain the loop is consulted at judgement points, above the floors named in the table below. The principles are divided between floors, which are never traded away, and guidance, which describes the standard treatment. Where a choice is genuinely open, name the default in one line, check it against the facts of this case, and move only where a case reason says to; concluding that the standard choice is right is a valid outcome when the reason is this case's, stated in one sentence.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Author](Author/Author.md) | The standard treatment (Attention: Attention is a budget, not a blanket.) — until the bend: The change is a revert — the description needs why it was reverted, not why it was written. | The component's floors; its bend states where the standard gives |
| [Feedback](Feedback/Feedback.md) | The standard treatment (Comment's: A comment's weight is information the author cannot infer.) — until the bend: The disagreement is about taste — no reasoning settles it, and a tiebreaker has to be named. | The component's floors; its bend states where the standard gives |
| [Reading](Reading/Reading.md) | The standard treatment (Artefact: The artefact worth reading is the input, not the output.) — until the bend: The diff is generated — reading line by line reviews the output, not the input. | The component's floors; its bend states where the standard gives |
| [Risky Changes](Risky Changes/Risky Changes.md) | The standard treatment (Dangerous: The dangerous case is the default when the check is missing.) — until the bend: The risky change is a dependency upgrade — the diff is a lockfile and the risk is in a changelog nobody read. | The component's floors; its bend states where the standard gives |
| [Scope](Scope/Scope.md) | The standard treatment (Correct: A change can be correct and still be wrong for the system.) — until the bend: The change is a rename across forty files — design review is noise and the mechanical diff needs only a check. | The component's floors; its bend states where the standard gives |
| [Size](Size/Size.md) | The standard treatment (Change's: A change's cost is context, not lines.) — until the bend: The split produces two changes that cannot ship separately — the small pull request is then a broken one. | The component's floors; its bend states where the standard gives |
| [Test Review](Test Review/Test Review.md) | The standard treatment (Assertions: Assertions on steps couple the test to a structure that will change.) — until the bend: The assertion is a snapshot — it fails on any change and passes on a wrong one that keeps the shape. | The component's floors; its bend states where the standard gives |

→ Consult this principle at every judgement point in this domain: name the default, check it against the floors below and the facts of this case, and keep or move from it for a stated case reason.

Stated by [Code Review](SKILL.md).
