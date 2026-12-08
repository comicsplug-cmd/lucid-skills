---
id: links
component: links
domain: seo
summary: Build the internal hierarchy on purpose, and earn external links by being worth citing.
load_when: Pages are not ranking, or a site restructure is planned — "we have 400 pages and only the home page gets traffic".
bends_when: the citation graph is closed or local — links are memberships and directories, and better content moves none of them
sources: [growthmemo, detailed, ahrefs-blog]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## What good looks like

Every page worth ranking is reachable from the home page in three clicks, with anchor text that describes it. External links arrive because something on the site is worth citing, not because a budget bought them.

## How to

1. Map the hierarchy deliberately: home, category, detail. A page with no internal links pointing at it is an orphan, and an orphan ranks for nothing.
2. Write anchor text that names the target's topic. "Click here" and "read more" describe nothing and pass nothing useful.
3. Distribute internal links by value. The pages that earn revenue or answer the core query get more internal links than the newest post.
4. Curate rather than enumerate. A navigation with four hundred links dilutes every one of them; a set of forty passes more authority per link.
5. Earn external links with something citable — original data, a working tool, a definitive reference. Purchased links are a penalty risk, not a shortcut.
6. Disavow only for a manual action or an obvious attack. The tool is for damage, not for housekeeping, and a tool-generated list often removes links that were helping.
7. Audit quarterly: broken internal links, redirect chains, and pages that lost their inbound links in the last restructure.

## Worked example

```
×  <a href="/guides/caching">Click here</a>
✓  <a href="/guides/caching">HTTP caching and freshness</a>
```

Same destination, one of them tells the crawler and the reader what is on the other side.

## Variations

- **Programmatic pages** (one template, many data rows) work when each page has something unique — inventory, prices, local detail. Without it, they are thin pages at scale.
- **Pillar and cluster** structures concentrate authority on one hub and feed it from long-tail pages; the hub needs links from every cluster page.
- **`nofollow`** on user-generated links is a spam control, not a ranking lever; it has been a hint for years.
- **Redirects after a restructure** pass most authority, but only if they are one hop and permanent.

## Where this bends

Assumes a link can be earned by being citable. In a closed graph — trade bodies, legal citations, directories —
the links are memberships, and better content moves none of them. `detailed`

## Signals you got it wrong

- Pages in the sitemap with no internal links at all.
- Anchor text that is a keyword stuffed into every link on the page.
- A site-wide footer linking to 200 pages on every page.
- A disavow file built from a third-party toxicity score, with no manual action.
- Redirect chains three hops long after two restructures.
