---
type: principle
priority: must-follow
---

# Default

**The default answer is the average answer, and the average answer is not shipped.**

The first answer that comes to mind is the average of everything already made in this craft, and it feels right because it is familiar. Name that default in one line before acting. Then name its well-known opposite: that is the second answer, and it is a default too. Refuse both unless the case truly asks for one, and move instead to a third answer that comes from a fact of this case — its project, audience, constraints or odd details. A choice that could only belong here is the goal; a choice that could belong anywhere is the default wearing new clothes. Do not swap one cliche for its opposite, and do not treat the escape as a habit: if the move you are making is the move you made last time, it is a default now. This loop governs only choices left open. Where no choice is open, or the user asked for the plain standard version, it passes silently. In this domain the loop is binding. The principles in this skill describe standard good practice, which is exactly the default; use them as the floor to stand on, then move toward what is specific to this case. Every consequential choice should carry a reason you can say in one sentence, and the reason must come from this project, not from taste in general. Before showing the work, ask: could this be the answer to a different project? Is this what most people would make first? Can I say why it fits here in one sentence? If the first two answers are yes, move it.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Docs Testing](Docs Testing/Docs Testing.md) | Start from the standard treatment (Checks: External link checks should warn rather than block.) — until the bend: The example is a UI flow or a vendor console — there is nothing to execute, and the check is a scripted browser or a screenshot diff. | The component's invariants still hold; the bend names where they give |
| [Forms](Forms/Forms.md) | Start from the standard treatment (Form: The reader's need decides the form, not the subject.) — until the bend: The page serves two needs at once — a feature landing page explains and then lists, and each audience leaves because the other is in the way. | The component's invariants still hold; the bend names where they give |
| [Maintenance](Maintenance/Maintenance.md) | Start from the standard treatment (Documentation: Repeated questions are documentation defects with a known fix.) — until the bend: The behaviour changed in a dependency or behind a flag — no diff in the repository touches the page, so nothing triggers the update. | The component's invariants still hold; the bend names where they give |
| [Reference](Reference/Reference.md) | Start from the standard treatment (Difference: A version difference is information the entry must carry.) — until the bend: The behaviour differs by version — a uniform entry hides the difference, and the version table has to live inside it. | The component's invariants still hold; the bend names where they give |
| [Release Notes](Release Notes/Release Notes.md) | Start from the standard treatment (Breaking: Breaking changes are a risk signal, so they lead.) — until the bend: The only consumer is the team that wrote it — the notes are a record for the archive and the migration path is the pull request. | The component's invariants still hold; the bend names where they give |
| [Structure](Structure/Structure.md) | Start from the standard treatment (Minutes: The first five minutes are the only path most readers take.) — until the bend: The reader lands deep from search — the structure they experience is one page's headings, not the site's navigation. | The component's invariants still hold; the bend names where they give |
| [Style](Style/Style.md) | Start from the standard treatment (Check: A claim the reader cannot check is a claim they must discount.) — until the bend: The page explains why rather than how — present-tense imperatives describe a procedure that is not there, and the tense has to carry causation. | The component's invariants still hold; the bend names where they give |
| [Tutorials](Tutorials/Tutorials.md) | Start from the standard treatment (Arriving: A reader arriving midway has none of the state earlier steps built.) — until the bend: The reader arrives at step six from a search — none of the state the earlier steps created exists, so each step must state what it assumes. | The component's invariants still hold; the bend names where they give |

→ Follow this principle first in every component of this domain: name the default in one line, refuse it and its opposite, and move toward a fact of this case, with a one-sentence reason for every consequential choice.

Stated by [Technical Documentation](SKILL.md).
