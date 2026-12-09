---
id: site-moves
component: migrations
domain: seo
summary: Map every old URL to one new one, and treat the move as finished when the numbers recover, not when it deploys.
load_when: Changing a domain, a URL structure or a platform — "we're moving to a new domain next month".
bends_when: the old URL list was never recorded — there is nothing to map from, and recovery starts at an archived sitemap
sources: [google-site-move, essentials, seroundtable, learningseo]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**Authority lives at the old URL until it is told to move.** Without a map from old to new, every signal attached to the old address is stranded. → Export every URL with traffic or links before the move.

**A blanket redirect to the home page is a soft 404.** It tells the system the destination has no equivalent, so nothing passes and the page drops out. → Map each old URL to its closest equivalent.

**Each hop leaks and delays.** A chain of redirects spends crawl budget and dilutes the signal at every step. → Point old URLs directly at the final destination with a single 301.

**Deployment is the start, not the finish.** Traffic can recover or fail in the weeks after launch, so the move is only done when the numbers return. → Watch weekly until recovery and keep the old domain serving redirects.

## What good looks like

Every old URL that has traffic or links maps to exactly one new URL, with a single 301 hop. The change of address is submitted on launch day, and the traffic curve is watched until it returns.

## How to

1. Crawl the old site and export every URL that has traffic or inbound links — not just the sitemap, which lists what you published, not what ranks.
2. Build a 1:1 map, and map the rest to the closest equivalent. A blanket redirect to the home page is treated as a soft 404 and passes nothing.
3. Use 301 for permanent moves. Point old directly at final: a chain of three redirects wastes crawl budget and leaks authority at each hop.
4. Keep the old domain resolving and serving 301s for at least a year, longer if links are still arriving. Letting it lapse returns the traffic to nobody.
5. Rewrite internal links to the new URLs, so the redirect is only for external traffic and old bookmarks.
6. Submit the change of address and the new sitemap, and keep both sitemaps live through the transition.
7. Watch weekly for eight weeks: crawl errors, indexed pages, rankings, traffic. Recovery is the finish line; deployment is the start.

## Worked example

```
/old/pricing        → 301 → /pricing
/old/blog/post-42   → 301 → /blog/http-caching
/old/category/*     → 301 → /categories        (closest equivalent, not home)
```

## Variations

- **Domain change and restructure at once** doubles the risk — do the move first, restructure after the numbers recover.
- **Protocol changes** (http to https) are the same procedure with HSTS added, and are usually safe to combine with nothing else.
- **JavaScript-rendered sites** need the redirects at the server, not in client-side routing, or a crawler sees a 200 with an empty page.
- **International moves** need the hreflang set rebuilt for the new URLs, or every locale loses its annotations.

## Where this bends

Assumes the old URLs are known. A rebuild that never exported them leaves nothing to redirect from; recovery
starts at an archived sitemap, and some of the loss is unrecoverable. `google-site-move`

## Signals you got it wrong

- Every old URL redirecting to the home page.
- A 302 used for a permanent move, so the old URL stays in the index.
- Redirect chains, because each restructure added a hop.
- The old domain allowed to expire in month three.
- Traffic watched for a week and declared recovered.
