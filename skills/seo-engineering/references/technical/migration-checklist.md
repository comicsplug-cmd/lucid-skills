# Migration Checklist

A migration is the highest-risk event in search. Every line below is a check with a rollback path.

## Before the change

- [ ] Full URL inventory: status, organic sessions, top queries, backlinks per URL
- [ ] Which URLs earn >80% of organic traffic — these are the ones to protect
- [ ] One-to-one redirect map, reviewed line by line
- [ ] New URL patterns fixed and documented (no further changes mid-migration)
- [ ] Templates render server-side HTML for indexable content
- [ ] Canonicals, hreflang, sitemaps updated to the new pattern
- [ ] Internal links rewritten in content, not only in navigation
- [ ] robots.txt identical in staging and production intent
- [ ] Structured data validated on the top 50 URLs
- [ ] Analytics and Search Console verified on the new property
- [ ] Rollback plan with an explicit trigger

## Redirect rules

| Rule | Reason |
|---|---|
| 301, single hop, to a live 200 page | Chains and 302s dilute and confuse |
| Never redirect to the homepage at scale | It is a soft 404 for every affected URL |
| Preserve query parameters that matter | Tracking survives; faceted duplicates do not |
| Keep old URLs responding indefinitely | Backlinks and printed material outlive the migration |
| Map by intent, not by string similarity | A near-match page is worse than a category page |

## During

| Check | At | Fail looks like |
|---|---|---|
| Redirects resolve | T+1h | 404s or redirect chains on top URLs |
| Indexation begins | T+24h | No new URLs indexed after 48h |
| Server errors | T+1h | 5xx on high-traffic templates |
| Analytics continuity | T+1h | Sessions collapse to zero, or self-referrals appear |
| Sitemap accepted | T+48h | "Couldn't fetch" persisting |

## After

| Window | Compare | Action if down |
|---|---|---|
| 7 days | Indexed count, impressions by page group | Investigate indexation, not content |
| 30 days | Clicks by query group, position bands | Check relevance and internal links |
| 90 days | Traffic vs pre-migration baseline | Decide: fix, or roll back |

Expect a 2–6 week dip. A dip that deepens past week 6 is not normal variance.

## Common causes of a failed migration

| Cause | Prevention |
|---|---|
| Redirects mapped by regex | Map by URL, review by hand |
| Staging left `noindex` in a shared template | Environment-aware robots directive, tested |
| Old internal links never updated | Grep the content, not just the nav |
| New architecture deeper than the old | Keep commercial pages within three clicks |
| Hreflang pointing at old URLs | Regenerate from the new pattern |
| Analytics tag lost on new templates | Verify events before launch |

## Rollback

A rollback is a real option only if prepared before launch.

- Keep the old deployment runnable for 30 days.
- Redirects must be reversible: the map is data, not code.
- The trigger is written down: "if organic sessions are below 70% of baseline at day 30, roll back".

Rolling back after three months is a second migration, not a rollback.
