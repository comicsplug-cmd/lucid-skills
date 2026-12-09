---
id: structure
component: structure
domain: technical-documentation
summary: Organise by what the reader is trying to do, and make the first five minutes work.
load_when: Laying out a doc set, or readers cannot find what exists — "nobody can find anything in our docs".
bends_when: the reader lands deep from search — the structure they experience is one page's headings, not the site's navigation
sources: [diataxis, ms-style]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**Readers arrive with a task, not an org chart.** They search for "deploy this", not for the team that owns deployment, so a nav mirroring the repository makes them translate your structure into their goal first. → Name pages after the goal, verb first, and organise by task.

**The first five minutes are the only path most readers take.** A quickstart that requires two other pages first asks the reader to discover the doc set before they can use the product. → Make one path install, configure minimally and prove it works, with everything else reachable from its end.

**A search result is a page's title and one heading.** Most readers never see the navigation, so the structure they experience is the heading outline of the page they landed on; a breadcrumb is the only evidence other pages exist. → Make each page's headings self-explanatory and keep one canonical page per topic.

**A visible archive of stale pages is a search result that lies.** Old pages keep ranking and keep being trusted after the feature is gone, whereas a deleted page becomes a 404 that someone can fix. → Delete removed pages in the same release rather than moving them to an archive.

## What good looks like

A reader with a goal reaches the page for it in two clicks, and a reader with no goal has one obvious path
that ends in something working.

## How to

1. Organise by task, not by internal architecture. Readers arrive with "deploy this", not "the
   orchestration layer".
2. Make the first five minutes a single path: install, configure the minimum, prove it works. Everything
   else is reachable from the end of that path.
3. Put the navigation in the shape of the four forms — start here, how-to, reference, explanation — rather
   than in the shape of the team that wrote it.
4. Name pages after the goal, verb first: "Rotate a signing key", not "Key Management". A title is the only
   search result most readers will see.
5. Keep depth in one place. If three pages explain retries, the reader will read the wrong one and believe
   it.
6. Put the version and the date on anything version-specific. A page with no version is a page that will be
   wrong without anyone noticing.
7. Delete rather than archive. A visible archive of stale pages is a search result that lies; a deleted page
   is a 404 that gets fixed.

## Worked example

```
Start here
  Quickstart                 → a working request in 5 minutes
How-to
  Rotate a signing key
  Migrate from v1
Reference
  API                        (generated)
  Error codes
Explanation
  Why requests are signed
```

Four sections, one path in, and the reference generated so it cannot be stale.

## Variations

- **Single README** for a small project: what it is, one example, a link to the full docs. Resist growing it
  into the doc set.
- **Docs beside the code** for an internal library, so the page changes in the same review as the behaviour.
- **Tutorial series** when the system cannot be shown working in five minutes — but say so at the top, so
  the reader knows the cost before starting.

## Where this bends

Assumes the reader enters at the top. Most arrive from a search result at a deep page, so the structure they
meet is one page's headings and a breadcrumb; the navigation serves the minority. `diataxis`

## Signals you got it wrong

- A nav that mirrors the repository structure.
- "Miscellaneous" or "Other" as a section.
- Search returning three pages about the same thing, all slightly different.
- A quickstart that requires reading two other pages first.
