# Clustering and Page Mapping

## One intent, one page

A cluster is a set of queries one page can satisfy coherently. Mapping clusters to URLs is the page
plan; everything else in SEO follows from it.

## Cluster or separate page

| Signal | Same page | Separate pages |
|---|---|---|
| Same intent class | Yes | No |
| Same object ("reconciliation") | Yes | — |
| Different object ("payroll") | — | Yes |
| One is a subtopic | Often yes | If depth or audience differs materially |
| Different audience ("for accountants" / "for founders") | — | Usually separate |
| Different format required (tool vs guide) | — | Yes |

## Building the map

```markdown
Cluster: reconciliation (head: "invoice reconciliation software")
Pillar:  /product/reconciliation            transactional
Children:
  /guides/reconciliation-process            informational
  /compare/reconciliation-vs-spreadsheet    commercial investigation
  /guides/multi-currency-reconciliation     informational, sub-intent
  /pricing                                  transactional, sitewide
Queries: 34 mapped · 6 unassigned (need a page or an exclusion)
```

Record unassigned queries. A query with no page is either an opportunity or a deliberate exclusion, and
both are decisions.

## Cannibalisation

Detect:

- the same query appears in the top 10 for two URLs;
- titles overlap by more than 60%;
- one page links to another for the same term;
- impressions split roughly evenly across two URLs.

Resolve in this order:

1. **Merge** into the stronger URL, redirect the weaker.
2. **Differentiate** intent explicitly (comparison vs how-to).
3. **Canonicalise** only if the content is genuinely duplicate.

Never resolve it by adding the keyword to both.

## Internal link plan

| Link | From | To | Anchor |
|---|---|---|---|
| Up | Child | Pillar | Head term, varied |
| Sideways | Child | One sibling | Sub-intent phrase |
| Down | Pillar | Every child | Child's primary query |
| In | Strong existing page | New page | Descriptive, natural |

Three internal links minimum per new page, from pages that already have authority. A page linked only
from the sitemap is a page nobody crawls.

## Priority

```
Priority = demand × intent_fit × achievability ÷ effort
```

| Factor | 1 | 5 |
|---|---|---|
| Demand | <50/mo, unproven | >2,000/mo, commercial |
| Intent fit | Informational, far from product | Transactional |
| Achievability | Strong brands, deep pages | Thin or no dedicated page |
| Effort | Needs original research | Writable from existing material |

A cluster with demand 5 and achievability 1 is a content-marketing project. Say so, and let
`content-marketing` decide whether it is worth doing at all.

## Mapping rules

1. Never map two clusters to one URL. The page will serve neither intent.
2. One pillar per cluster, linked from navigation or a hub.
3. Do not start a second cluster before the first has five children live.
4. Re-map after any migration; old URLs in the map are how redirects get missed.
5. Keep the map in the repo or the CMS, not in a spreadsheet that nobody opens.
