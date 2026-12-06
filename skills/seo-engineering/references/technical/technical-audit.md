# Technical Audit

## Order of checks

Fix in this order. A relevance fix on an unindexed page is wasted work.

```
1. Crawlable     → can the crawler reach it at all
2. Indexable     → is it allowed in, and does it stay
3. Renderable    → does the crawler receive the content a user sees
4. Canonical     → is the right URL the one that counts
5. Fast enough   → does it meet the page-experience bar
6. Structured    → does the markup match the content
```

## Crawl and index

| Check | How | Fail looks like |
|---|---|---|
| robots.txt blocks | Fetch `/robots.txt`, test key paths | `Disallow: /` left from staging |
| Meta robots | Fetch page, read `robots` meta and `X-Robots-Tag` | `noindex` shipped in a template |
| Sitemap | Fetch `/sitemap.xml`, compare to indexable URLs | Sitemap lists 404s and redirects |
| Status codes | Crawl, group by code | Soft 404s returning 200 with "not found" |
| Orphan pages | Compare crawl set to sitemap and internal links | Pages with no inbound internal link |
| Crawl depth | Count clicks from root | Commercial pages at depth 5+ |
| Duplication | Compare titles, canonicals, parameters | Faceted URLs indexed at scale |
| Pagination | Check `rel=next/prev` handling and crawlable links | Infinite scroll with no links |

## Rendering

The only test that matters: what does the crawler receive, not what the browser shows.

1. Fetch the URL with JavaScript disabled and compare the text to the rendered version.
2. If key content is missing, the page depends on client rendering.
3. Check whether the framework's rendering mode produces server HTML for that route.
4. Verify that links are `<a href>` in the served HTML, not click handlers.
5. Confirm that the rendered and served titles, canonicals, and structured data agree.

Escalate implementation to `web-engineering` with the route, the missing content, and the expected
output.

## Architecture

| Rule | Reason |
|---|---|
| Commercial pages within three clicks of root | Crawl budget and internal equity |
| One URL pattern per content type | Predictable canonicals, simpler redirects |
| Stable URLs; no dates or IDs unless they are permanent | Migration cost compounds |
| Hub page per intent cluster, linking to children | Concentrates relevance and crawl paths |
| Breadcrumbs with structured data | Navigation plus rich result eligibility |

## Migration checklist

A migration is the highest-risk SEO event. Every line is a check, not a suggestion.

- [ ] Full URL inventory exported, with status, traffic, and backlinks per URL
- [ ] One-to-one redirect map, reviewed line by line; no blanket rules
- [ ] Redirects return 301, single hop, to a live 200 page
- [ ] Canonicals, hreflang, and sitemaps updated to the new pattern
- [ ] Internal links rewritten in content, not only in navigation
- [ ] robots.txt and meta robots identical in staging and production intent
- [ ] Analytics and Search Console properties verified on the new domain or path
- [ ] Structured data validated on the top 50 URLs
- [ ] Post-launch crawl at 24h, 7d, 30d; compare indexed counts and query coverage
- [ ] Rollback plan, with the trigger that would use it

## Diagnosing a traffic drop

Segment before theorising.

| Segment | Question | Likely cause if isolated |
|---|---|---|
| By page group | Which pages lost? | Template change, content removal |
| By query group | Branded or non-branded? | Branded-only drop suggests a site or brand issue, not ranking |
| By device | Mobile only? | Rendering or page-experience regression |
| By country | One market? | Localisation, hreflang, or a regional block |
| By position band | Positions 1–3 or 8–20? | Top loss suggests penalty or competitor; mid loss suggests relevance |
| By date | Step change or slide? | Step: deployment or manual action. Slide: competitor or decay |

Only after segmentation: check index status, then manual actions, then deployments, then competitors.

## Tooling honesty

Third-party crawlers and rank trackers are samples, not ground truth. Their index differs from the
engine's, their volumes are modelled, and their positions are personalised.

State the tool, the date, and the limitation in the finding. A rank-tracker position is evidence of a
trend, not of a ranking.
