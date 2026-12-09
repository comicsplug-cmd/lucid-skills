---
id: tutorials
component: tutorials
domain: technical-documentation
summary: Teach one skill by doing, in a sequence where every step works before the next one is introduced.
load_when: Writing a getting-started guide — "people read the docs and still can't get it running".
bends_when: the reader arrives at step six from a search — none of the state the earlier steps created exists, so each step must state what it assumes
sources: [divio, diataxis]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A tutorial is a path, not a reference with numbers.** Its guarantee depends on one next step per step; adding alternatives multiplies the states the reader must track and the author must test. → Pick one package manager, one database and one target, and put the options in a different document.

**Expected output is how the reader knows they are still on the path.** Without "you should see Y" after each command, a wrong result looks like a later step's problem and the reader continues into an increasingly broken state. → Write each step as an action with a checkable result.

**A reader arriving midway has none of the state earlier steps built.** Search sends people to the one step that mentions their problem, bypassing the files, variables and assumptions it depends on. → State at each step what it assumes and how to reach that state.

**The tutorial that passes on the author's machine proves nothing.** That environment is already configured, so the failure modes a new reader hits are invisible there. → Test the whole sequence on a clean environment before publishing and again each release.

## What good looks like

The reader finishes with something working. Every step is runnable in order, nothing is explained before it is needed, and the tutorial teaches one skill rather than surveying the product.

## How to

1. Pick one skill and one outcome: "deploy a service that answers on port 8080". A tutorial that also covers configuration, scaling and observability teaches none of them.
2. Write the steps as actions with expected output. "Run `X`. You should see `Y`." The expected output is what tells the reader they are still on the path.
3. Make every example complete and runnable. Elided code with `…` is where readers fall off, because they cannot tell what they were supposed to fill in.
4. Explain after the step, not before. A paragraph of theory before the first command is a paragraph nobody reads.
5. Remove choices. One package manager, one database, one deployment target. A tutorial that offers three paths triples the surface that can break.
6. Test the whole sequence on a clean environment before publishing, and again on every release. The quickstart is the page where one broken step loses the reader entirely.
7. End with a working artefact and a next step that is a different document — a how-to for a real task, or a reference for the options just used.

## Worked example

```
1. Run `docker run -p 8080:8080 ghcr.io/acme/api:3.2`
   You should see: "listening on :8080"
2. Run `curl localhost:8080/health`
   You should see: {"status":"ok"}
```

Two steps, two expected outputs, one working service.

## Variations

- **Interactive tutorials** (a sandbox or a REPL) remove installation friction and need a fallback for readers who cannot run them.
- **Video** suits demonstration and not reference; pair it with the text steps, never replace them.
- **Multi-part tutorials** must each end in a working state, because most readers stop after part one.
- **Framework-specific variants** should be separate pages, not conditional blocks inside one page.

## Where this bends

Assumes the reader starts at step one. A reader arriving at step six from a search has none of the state the
earlier steps created; each step states what it assumes and how to get there. `divio`

## Signals you got it wrong

- Step three requires a value defined in step seven.
- Code samples with `...` where the reader must guess.
- A prerequisites section with nine items and no versions.
- The tutorial passes on the author's machine and fails on a clean one.
- It ends with "now you understand the basics" and no working artefact.
