# Content Audit

## Why audit before writing

Most content programmes have a distribution problem disguised as a production problem. Pruning and
refreshing existing pages usually returns more than a new post.

## The four buckets

| Bucket | Signal | Decision |
|---|---|---|
| Performers | Traffic and assisted conversions above median | Protect, refresh, add internal links |
| Latent | Ranks 8–20, decent intent | Rewrite and re-optimise — cheapest win available |
| Decaying | Down >30% year over year | Update, merge, or redirect |
| Dead weight | No traffic, no links, no conversions in 12 months | Delete or redirect |

Deleting content feels like losing work. Keeping it costs crawl budget, dilutes topical focus, and
misleads readers who land on a stale page.

## Data to collect

| Field | Source | Use |
|---|---|---|
| Sessions, 12 months | Analytics | Trend, not a single month |
| Entrances | Analytics | Pages that actually get found |
| Assisted conversions | Analytics or CRM | Business value, not just traffic |
| Ranking queries | Search Console | Intent alignment |
| Referring domains | Backlink tool | Value that survives a rewrite |
| Last updated | CMS | Staleness signal |
| Word count, format | CMS | Merge candidates |

## Scoring

```
Keep score = (12-month sessions × 0.4) + (assisted conversions × 0.4) + (referring domains × 0.2)
```

Then override the score with judgement:

- a page with 12 sessions but 9 referring domains is a link asset — keep and improve;
- a page with traffic and zero conversions may be answering the wrong intent — check before deleting;
- a page that duplicates a better one should merge, regardless of its own traffic.

## Merge, redirect, delete

| Action | When | Method |
|---|---|---|
| Merge | Two pages answer the same intent | Combine the stronger, redirect the weaker |
| Redirect | Page has no unique value, has links | 301 to the closest relevant page |
| Delete | No traffic, no links, no conversions, no strategic role | Remove; ensure no internal links remain |
| Refresh | Right intent, stale content | Update facts, add proof, improve structure |

Never delete a page with referring domains without redirecting it.

## Refresh checklist

- [ ] Facts and prices current, with sources
- [ ] Title and description still match intent
- [ ] Sections answer the question in the order it is asked
- [ ] Proof updated (customers, numbers, screenshots)
- [ ] Internal links in and out
- [ ] Structured data still valid
- [ ] Publish date updated only if the content materially changed

## Reporting the audit

```markdown
Audited: 84 pages · Keep 31 · Refresh 22 · Merge 14 · Redirect 11 · Delete 6
Traffic in the delete/redirect set: 0.4% of organic sessions, 0 conversions.
Links recovered by redirect: 38 referring domains.
Expected effect: fewer thin pages, clearer clusters, faster crawling of commercial pages.
```

Quantify what is being removed. "We deleted 40 pages" without numbers reads as vandalism; with numbers
it reads as management.

## Cadence

Quarterly for a programme under 200 pages; twice a year above that. Re-audit the same fields so the
comparison holds.
