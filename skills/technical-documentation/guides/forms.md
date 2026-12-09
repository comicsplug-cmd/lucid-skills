---
id: forms
component: forms
domain: technical-documentation
summary: Name the form before writing, because each of the four answers a different need.
load_when: Starting a document, or a page that serves nobody because it serves everybody — "what kind of doc is this".
bends_when: the page serves two needs at once — a feature landing page explains and then lists, and each audience leaves because the other is in the way
sources: [diataxis, google-style]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**The reader's need decides the form, not the subject.** The same API can be taught, looked up, understood or acted on, and those four intents need incompatible shapes; a page with no assigned form becomes explanation by default. → Name the need first and let it fix the structure before writing a line.

**A page that serves two needs serves neither.** A landing page that explains and then lists puts a skimmer and a student on one scroll, and each finds the other's content in the way. → Give a page one form and link the other need rather than appending it.

**A tutorial interrupted by reference stops being a tutorial.** Alternatives, tables and tangents break the single guaranteed path, and the reader can no longer tell which parts are required. → Keep each form's content contiguous and put the other forms behind entry points.

**The opening line is a routing decision.** Readers decide in a paragraph whether to read on, dip or look up; a page that opens with its topic instead of their need gives them nothing to decide with. → State the need and the endpoint in the first sentence.

## What good looks like

Every page is one of four forms, and its shape tells the reader which within a paragraph — so they know
whether to read it start to finish, dip into it, or look something up.

## How to

1. Pick the form from the reader's need, not from the subject. Diátaxis names four: **tutorial** (I am
   learning, take me through it), **how-to** (I have a goal, give me the steps), **reference** (I need the
   facts, look them up), **explanation** (I want to understand why).
2. Let the form decide the structure. A tutorial is a single guaranteed path with no alternatives; a how-to
   is a set of steps with conditions; reference is exhaustive and flat; explanation is discursive.
3. Keep the forms apart on the page. A tutorial interrupted by reference tables stops being a tutorial, and
   a reference page with a tutorial in it is unusable for lookup.
4. Write the opening line as the reader's need: "This tutorial takes you from a clean checkout to a running
   request" tells them to keep reading; "This page covers configuration" tells them nothing.
5. Put the prerequisites where the reader hits them, not in a separate document. A tutorial that begins
   "you will need X" and never mentions it again is a tutorial that fails at step 4.
6. Use the form name in the title or the nav. Readers navigate by intent, and a section called "Guides"
   containing tutorials and reference makes them read all three.

## Worked example

| Need | Form | Shape | Ends with |
|---|---|---|---|
| learn the system | tutorial | one path, no choices | something working |
| accomplish a task | how-to | numbered steps, conditions | the task done |
| look up a parameter | reference | flat, exhaustive, alphabetical | nothing — it is a lookup |
| understand a decision | explanation | prose, trade-offs, history | a mental model |

A single page trying to be all four ends up as the fourth one nobody finishes.

## Variations

- **README as an entry point** rather than a form: what it is, who it is for, and links to the four. It is
  a signpost, and signposts are allowed to be short.
- **Runbook** as a specialised how-to, written for someone woken at 03:00: symptom, check, action.
- **ADR** as a specialised explanation, with a decision and its consequences rather than a narrative.

## Where this bends

Assumes one form per page. A feature landing page explains and then lists options; the two audiences want
opposite things from the same scroll, and the split is a link, not a section. `diataxis`

## Signals you got it wrong

- A page titled "Overview" that is really a tutorial with the steps removed.
- Reference that is incomplete, so readers learn the API by reading source.
- A tutorial with three alternatives at step 2, none of them tested.
- Every page a wall of prose, because nothing was ever assigned a form.
