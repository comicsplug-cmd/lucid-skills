# On-Page and Linking

## Page specification

SEO specifies the page; `content-marketing` writes it. A specification that a writer can execute and an
engineer can verify:

```markdown
### Target
Primary query:      invoice reconciliation software
Intent class:       transactional
Secondary queries:  reconciliation tool for accountants; automate invoice matching
Cluster:            reconciliation (head)

### Required content
- Answer the primary query in the first 100 words.
- Section: what reconciliation actually involves (the manual workflow).
- Section: the three failure modes (duplicates, partial payments, multi-currency).
- Section: how the product handles each, with a screenshot per mode.
- Section: pricing expectation, or a link to pricing.
- Proof: one named customer outcome, if permission exists.

### Metadata
Title:        Invoice Reconciliation Software for Finance Teams | [Brand]   (≤ 60 chars)
Description:  Reconcile invoices across systems in a day. Import, match, and audit in one place.  (≤ 155)
H1:           Invoice reconciliation software
Canonical:    self
Structured:   SoftwareApplication + Offer (matches visible pricing)

### Links
In:  from /guides/reconciliation, /product/finance, /blog/month-end-close
Out: /pricing, /product/integrations, /guides/audit-trail
```

## Titles and headings

| Element | Rule | Common failure |
|---|---|---|
| Title | Primary query near the front; brand at the end; ≤ 60 chars | Keyword stuffing, duplicated across pages |
| Meta description | The promise plus the differentiator; ≤ 155 chars | Auto-generated from the first paragraph |
| H1 | One per page, matching intent, not necessarily identical to the title | Three H1s from a template |
| H2s | The questions a buyer asks, in order | "Features", "Benefits", "Contact" |

Titles and descriptions are claims. They obey `standards/claims-and-disclosure.md`: no superlative that
cannot be substantiated.

## Content fit

The page must be the best available answer to the intent, not a page that mentions the keyword.

| Intent | What the page must contain | What it must not be |
|---|---|---|
| Transactional | Price or path to price, proof, next step | A 2,000-word essay above the CTA |
| Comparison | Criteria table, honest trade-offs, named alternatives | A page that concludes "we win" on every row |
| Informational | A complete answer, in the order asked | A teaser that requires a demo |
| Problem-aware | The problem named in the buyer's words, then the mechanism | A feature list with the problem implied |

Depth is not length. A 400-word page that answers the query beats 2,000 words that circle it.

## Internal linking

Internal links are how relevance and crawl budget move through a site.

| Rule | Reason |
|---|---|
| Link from a stronger page to the page you are trying to rank | Passes equity and crawl attention |
| Anchor text describes the destination, varied naturally | Over-optimised anchors look manipulative |
| Every commercial page is linked from at least two hubs | Avoids orphans and depth |
| Hub pages link to every child in the cluster | Concentrates topical relevance |
| No links in image-only navigation, no JS-only links | Crawlers need `href` |
| Cap repeated sitewide links to the same target | Diminishing value, diluted context |

## Structured data

Only markup that matches visible content. Mismatch is a manual-action risk.

| Type | Use when | Must match |
|---|---|---|
| `Organization` | Always, on the homepage | Legal name, logo, sameAs profiles |
| `BreadcrumbList` | Any page with breadcrumbs | The visible trail |
| `Product` / `Offer` | A purchasable item with a visible price | Price, currency, availability |
| `SoftwareApplication` | A software product page | Name, category, visible pricing |
| `FAQPage` | Visible Q&A on the page | The exact visible questions |
| `Article` | Editorial content | Headline, author, dates |

Validate with the engine's own tooling, and re-validate after any template change.

## Review checklist

- [ ] One H1, matching intent
- [ ] Primary query answered in the first 100 words
- [ ] Title and description unique across the site, within length, claims-compliant
- [ ] Canonical correct and self-referencing where appropriate
- [ ] Internal links in and out, with descriptive anchors
- [ ] Structured data present, valid, and matching visible content
- [ ] Images have alt text that describes the content, not the keyword
- [ ] Page is usable at 320px, and readable at 200% zoom
- [ ] No content hidden behind interaction that a crawler cannot reach
