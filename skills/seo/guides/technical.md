---
id: technical
component: technical
domain: seo
summary: Crawlable, indexable, and fast enough — in that order, because the later ones do not matter.
load_when: Pages are not indexed, traffic dropped, or a site migration is being planned — "Google won't index my site".
bends_when: the site is small — crawl budget is not a constraint, and effort spent on it is effort not spent on the pages
sources: [essentials, vitals, seroundtable, seofomo]
verified: 2026-12-07
recheck_by: 2027-03-07
---

## Principles

**The gates are ordered.** A page that cannot be reached cannot be helped by improving its quality, so work on the third gate before the first is wasted. → Check crawlable, then indexable, then rankable.

**A crawler follows links, not click handlers.** A `div` with a script is invisible to discovery, so a page can exist and never be found. → Use real `href` links for anything that must be indexed.

**Two canonicals for one topic split the signal.** Duplicates divide the authority that would have gone to one page, so the choice must be unambiguous. → Pick one canonical and make the others agree.

**A threshold passed is a baseline, not a ranking strategy.** Vitals at the 75th percentile remove a penalty but do not make a page worth ranking. → Treat the thresholds as a gate, then spend effort on content and links.

## What good looks like

Every page that should be indexed is reachable by a link, returns 200, and renders its content without
depending on a script that fails. The sitemap matches reality, and robots rules block only what should
be blocked.

## How to

1. **Check the three gates in order.** Crawlable (can Google reach it), indexable (is it allowed and
   canonical), rankable (is it good). A page failing gate one will never be helped by improving gate
   three.
2. **Make links real links.** An `<a href>` is crawlable; a `div` with a click handler is not. This is
   the single most common cause of pages that exist and are never found.
3. **Keep one canonical per topic.** Duplicates split signals. Pick the canonical, link to it, and
   redirect or `noindex` the rest — not both, which sends contradictory instructions.
4. **Render content server-side where it matters.** Client-rendered content can be indexed, but it is a
   queue with a delay and a failure mode. Critical content belongs in the initial HTML.
5. **Watch Core Web Vitals as a threshold, not a goal.** LCP, CLS, and INP at the 75th percentile; INP
   replaced FID on 2024-03-12 and good is 200ms or under. Passing is a baseline, not a ranking strategy.
6. **Test the migration before the switch.** Redirect map, crawl of the staging site, and a comparison
   of indexed URLs a week later. Most traffic losses are missing redirects, not lost rankings.

## Worked example

```
Symptom   400 product pages "discovered, not indexed".
Guess     "we need more content on them".
Check     Search Console URL inspection on one page.
Cause     the category listing paginates with a JS "load more"
          button and no <a href>. The pages are only reachable
          through the sitemap, so nothing links to them.

Fix       server-rendered pagination links with real hrefs.
Result    indexed within a week; the content never changed.
```

Gate one, not gate three. The rewrite would have been wasted.

## Variations

- **Single-page apps** — use real routes with server-rendered HTML, or accept that indexing is best-effort.
- **International** — `hreflang` pairs must be reciprocal, and each language needs a crawlable URL, not a
  cookie switch.
- **Large catalogues** — crawl budget is real. Faceted URLs multiply; block the combinations that no one
  searches for.
- **JavaScript-dependent content** — test with JavaScript disabled. Whatever is missing is what the
  crawler may see on a bad day.

## Where this bends

Assumes scale makes crawl a constraint. At fifty pages the crawl is one request; the ordering still holds, but
the work belongs to content and links, not to log analysis. `essentials`

## Signals you got it wrong

- The sitemap contains URLs that 404 or redirect.
- `robots.txt` blocks CSS or JS that the page needs to render.
- Canonical tags point at a page that is itself `noindex`.
- Indexed page count drops after a deploy and nobody checked the redirects.
