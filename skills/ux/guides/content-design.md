---
id: content-design
component: content-design
domain: ux
summary: Start from the user's need and answer it in the order they ask, then delete what does not serve the task.
load_when: Writing a page, a flow or a help article — "the page has all the information and users still call support".
bends_when: the content is a legal or safety notice — deleting what does not serve the task removes the part that carries the obligation
sources: [govuk-content, nng-heuristics]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A page exists for a stated user need.** Content serving none is decoration with a word count, and a page that cannot name its need cannot be judged for length. → Write the need as a sentence and remove anything that does not answer it.

**Reading order follows the user's questions, not the organisation's departments.** The user arrives asking what changed and what it costs, in that order; a departmental order makes them read past the answer. → Order by the questions and use the vocabulary from search logs and support tickets.

**Deleting what does not serve the task assumes the content is discretionary.** A legal or safety clause may exist for an obligation the reader did not ask about, so removing it in the name of clarity removes the thing the page must carry. → Mark mandatory wording and keep it intact while shortening everything around it.

**Empty, error and loading states are content.** They get written by whoever shipped the feature, in a different voice from the page, and are then the states users see most when something goes wrong. → Write them as part of the page and test comprehension on the real task.

## What good looks like

Every page exists for a stated user need and answers it in the order the user asks. The words are the ones users use, and anything that does not help the task has been removed rather than relocated.

## How to

1. Write the need as a sentence: "As someone renewing a licence, I need to know what changed and what it costs." Content that serves no stated need is decoration with a word count.
2. Order by the user's questions, not by the organisation's departments. The org chart is not a reading order.
3. Use the vocabulary from search logs and support tickets, not the internal glossary. A user who cannot find the word cannot use the page.
4. Structure for scanning: one idea per paragraph, the answer in the first sentence, headings that state the answer rather than the topic.
5. Remove what does not serve the task — history, policy preamble, mission statements. Every extra sentence is attention spent before the answer.
6. Write empty, error and loading states as content, not as a message engineering adds later.
7. Test comprehension with five users on the real task. Copy problems surface immediately, and they are cheaper to fix in words than in layout.

## Worked example

```
×  Our licensing framework has been updated to reflect…
✓  Your licence renews on 1 March. The price is £120, up from £95.
```

The second version answers the two questions the page exists for.

## Variations

- **Regulated content** (benefits, medical, legal) has mandatory wording; keep it in one block so it does not set the tone for the whole page.
- **Transactional flows** need content that names the consequence of each step, not a description of the step.
- **Help centres** split by task, not by product area; users arrive with a problem, not a taxonomy.
- **Localisation** changes length and formality; write short sentences that survive translation.

## Where this bends

Assumes the content is discretionary. A legal or safety notice cannot lose what does not serve the task — that
clause is the obligation, and the deletion is the defect. `govuk-content`

## Signals you got it wrong

- A page that opens with the organisation's history.
- Headings that are nouns ("Documentation", "Overview").
- Jargon the user has never typed into a search box.
- Empty states written by whoever shipped the feature, in a different voice.
- Content reviewed by stakeholders and never by a user.
