---
id: diagrams
component: diagrams
domain: architecture
summary: One diagram, one question, one audience, with the level stated.
load_when: Drawing architecture, or reading a diagram that does not answer the question — "I need a diagram people understand".
bends_when: the diagram is the only artefact — it drifts within a week and nobody notices, because there is nothing to diff
sources: [c4model, iso42010]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A diagram answers one question or none.** A picture for every audience gives each reader a view at the wrong level of detail. → State the question and the audience in the title before choosing a level.

**An unlabelled arrow is decoration.** Without protocol and direction the picture cannot tell a reader what a change in one box does to another. → Label every arrow with protocol and direction.

**The boundary is the content; the boxes are scaffolding.** What crosses the boundary and under what contract is the information an architecture diagram exists to carry. → Show the boundary and its crossings before adding internal detail.

**A diagram outside version control is accurate for one afternoon.** With nothing diffable, drift is invisible until someone compares the picture to the system by hand. → Keep the diagram beside the code and date it, or generate it from source.

**A different tool is not a different model.** Changing notation changes readability, not the system's boundaries or contracts. → Keep semantics stable and use the tool the team already has.

## What good looks like

Each diagram answers a single question for a named audience, its level is in the title, and every arrow
carries a protocol and a direction.

## How to

1. Pick the level from the question, using the C4 hierarchy: **context** for scope and neighbours,
   **container** for deployables and the protocols between them, **component** for responsibilities inside
   one container, **code** only when the code is the point.
2. Label every arrow with protocol and direction. An unlabelled arrow is decoration; a bidirectional arrow
   with no label hides the dependency you were trying to show.
3. One audience per diagram. A diagram for everyone is read by no one — the executive and the on-call
   engineer need different pictures of the same system.
4. Keep notation independent: use the tool the team already has, and keep the semantics consistent. A
   different tool is not a different model.
5. Show the boundary and what crosses it. That is the content of an architecture diagram; the boxes are
   only there to give the crossing something to land on.
6. Date the diagram and keep it beside the code. A diagram in a slide deck is accurate for one afternoon.

## Worked example

```
Title: Orders — container diagram (2026-12)
[web] --HTTPS--> [api] --SQL--> [(orders db)]
                  |
                  +--AMQP--> [fulfilment worker] --HTTPS--> [carrier API]
```

Four containers, three labelled protocols, one external dependency visible. The component-level detail
inside `api` is a separate diagram for a different reader.

## Variations

- **System landscape** above context level when the scope is a portfolio rather than one system.
- **Dynamic diagram** for one flow over time — a checkout, a webhook retry — which a static container
  diagram cannot express.
- **Deployment diagram** when the question is "where does this run", which is a different question from
  "what talks to what".
- **Viewpoint from ISO 42010** when the audience has a formal concern to satisfy: the standard's value is
  the vocabulary (stakeholder, concern, viewpoint, view), not a notation.

## Where this bends

Assumes the diagram is read. Where it is the only artefact it drifts within a week and there is nothing to diff. `c4model`

## Signals you got it wrong

- A diagram with no date, or one dated before the service it shows.
- Arrows without labels, or one arrow labelled "data".
- A code-level diagram of the whole system, which is a screenshot of the IDE.
- Three boxes and no boundary — nothing is being shown except that things exist.
