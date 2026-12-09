---
id: rendering-strategy
component: rendering
domain: web
summary: Choose where the HTML is produced, from the data's freshness and the reader's patience.
load_when: Starting a route, or when a page is slow to paint or stale on arrival — "should this be a static page or not".
bends_when: the content is per-user and must not be cached — a shared cache in front of personalised HTML serves one reader's page to another
sources: [mdn, webdev, mwg, overreacted, css-tricks]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A strategy follows from freshness and shareability, not from habit.** Whether the HTML differs per reader and whether it must be current at request time determine the option; a template inherited from another route answers neither question. → Write down the two facts and let them choose the strategy.

**Personalised HTML in a shared cache is a data leak.** A cache keyed only by path serves one reader's page to the next, so per-user output must be marked private or assembled outside the shared layer. → Separate shared HTML from per-user fragments and keep personalised responses out of the cache.

**A client-rendered page pays for its first paint twice.** The document arrives, then JavaScript arrives, then the content appears; an indexable or above-the-fold page cannot afford the second wait. → Server-render the shell for anything that must be seen or crawled before JS.

**A route with two strategies has both sets of failures.** Statically generated HTML that also fetches per-user data on mount inherits stale-cache bugs and hydration mismatches at once. → Keep one explicit strategy per route.

## What good looks like

Each route has a stated rendering strategy that follows from two facts: how fresh its data must be, and
whether the HTML can be shared between readers. The choice is written down, not inherited from a
template.

## How to

1. Answer three questions about the route:

   | Question | If yes | If no |
   |---|---|---|
   | Is the HTML the same for every reader? | can be shared | must be per-request |
   | Must it be current at request time? | dynamic | cacheable |
   | Does it need first paint before JS? | server-rendered | client-rendered |

2. Pick the strategy those answers imply:

   | Strategy | Use when | Cost |
   |---|---|---|
   | Static (SSG) | Shared, not time-critical | rebuild on change |
   | Incremental (ISR) | Shared, periodically fresh | stale window to accept |
   | Server (SSR) | Personalised or request-time | compute per request |
   | Client (CSR) | Behind auth, app-shaped, no SEO need | blank first paint |
   | Streaming | Slow data, shell is static | complexity in error handling |

3. Server-render the shell for anything indexable or above the fold. A client-rendered marketing page
   pays for its first paint twice: once for the document, once for the JavaScript that fills it.
4. Stream when one region is slow and the rest is ready. `renderToPipeableStream` (or the framework's
   equivalent) sends the shell, then the slow region, instead of blocking on the slowest query.
5. Keep the boundary explicit: one route, one strategy. A page that is statically generated *and* fetches
   per-user data on mount carries the complexity of both.

## Worked example

A pricing page: identical for everyone, changes when marketing edits it. Static with a short revalidate
window — not SSR. Server-rendering it spends compute on every request to produce identical bytes.

A dashboard: per-user, behind auth, no indexing. Client-rendered is fine; the empty first paint is
hidden behind the login redirect anyway.

## Variations

- **Islands / partial hydration** when the page is mostly static with a few interactive regions. Ships
  less JavaScript than full hydration; the cost is a smaller ecosystem.
- **Edge rendering** when latency to the origin dominates. Worth it when the data is also at the edge;
  otherwise the render is fast and the query is not.
- **No framework** for a genuinely static page. A build step and a client runtime for a page that never
  changes is a dependency with a vulnerability budget.
- **Client-side only** is correct for an internal tool where SEO is irrelevant and the app is
  long-lived in the tab.

## Where this bends

Assumes the HTML can be shared. Personalised output behind a shared cache serves one reader's page to another. `mwg`

## Signals you got it wrong

- A marketing page whose HTML contains no content — the crawler and the first paint both wait for JS.
- A "static" route that calls `fetch` with `no-store` — it is dynamic and nobody updated the docs.
- Two strategies on one route, and a hydration mismatch to prove it.
