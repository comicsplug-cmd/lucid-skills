---
id: boundaries
component: boundaries
domain: architecture
summary: Split where the rate of change differs, and prove the seam by replacing one side.
load_when: Deciding where a module or service ends, or a boundary keeps leaking — "everything is tangled together".
bends_when: the two sides change together — the boundary then costs a translation layer and buys nothing
sources: [iso42010, aws-wa, fowler-bliki, infoq]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A boundary that changes on both sides is a seam with no load.** Two components that always move together pay a translation layer for independent deployment they never use. → Split where rates of change differ and keep things that change together in one module.

**A boundary is proven by replacing one side.** A diagram shows an intention; the edit count after a swap shows whether the seam exists. → Swap an implementation and count the files edited outside it.

**Crossings cost latency and failure on every request.** A chatty boundary or one crossed each request couples availability more tightly than a shared process. → Count crossings and justify every network hop by an independent scaling or cadence need.

**Two writers to one table are one module.** Ownership follows the data, not the diagram, and the shared table is the real boundary. → Give each fact one writer and cross to readers through an API or an event.

**A boundary nothing checks erodes on the first deadline.** Without a mechanical rule, an import added under pressure quietly becomes permanent. → Enforce the direction with an import lint, architecture test or build rule.

## What good looks like

An implementation behind a boundary can be replaced without reading its internals, and the change touches
one side of the seam.

## How to

1. Split on rate of change, not on nouns. Things that change together stay together; things that change for
   different reasons, at different rates, get a boundary between them.
2. Apply the seam test: swap the implementation behind the boundary and see how many files outside it you
   edit. A change that requires editing both sides means one module wearing two names.
3. Count the crossings. A boundary crossed on every request is latency and failure coupling; a chatty
   boundary is worse than a shared process. Boundaries that cost a network hop need a reason.
4. Data ownership follows the boundary. Two modules writing one table are one module, whatever the diagram
   says.
5. Prefer the reversible split. A module in the same deployable is cheap to move later; a service is a
   permanent commitment — separate deploy, monitoring, on-call, and a version of its contract to maintain.
6. Enforce the direction mechanically — an import lint, an architecture test, a build rule. A boundary
   nothing checks is a boundary that erodes on the first deadline.

## Worked example

| Candidate split | Changes with | Crossings/req | Verdict |
|---|---|---|---|
| billing vs catalogue | different teams, different cadence | 0 | boundary |
| order vs order-line | always together | n/a | one module |
| auth vs everything | rarely, but on every request | 1 | keep in-process, one library |
| reporting vs transactional | daily vs per-request | 1 async | boundary, read replica |

The auth row is the interesting one: genuinely separate concerns, but a network hop on every request buys
nothing that a shared library does not.

## Variations

- **Modular monolith** when the team is small: enforce module boundaries in one deployable, extract later
  when a module's scaling or cadence actually diverges.
- **Service per team** when the org chart is the real constraint — Conway's shape, chosen deliberately
  rather than discovered.
- **Event boundary** where the coupling is "tell me when this happened" rather than "answer this question
  now", which removes the synchronous dependency entirely.

## Where this bends

Assumes the two sides change at different rates. Where they change together the boundary costs a translation layer and buys nothing. `fowler-bliki`

## Signals you got it wrong

- A shared database between two services, and a note explaining why it is temporary.
- One feature change that needs five coordinated deploys.
- A `common` or `shared` module that every other module imports.
- Boundaries drawn on the whiteboard that the import graph does not show.
