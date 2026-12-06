# Keywords and Intent

## Intent classes

Classify before you prioritise. Volume without intent is trivia.

| Class | Query shape | Page that satisfies it | Conversion distance |
|---|---|---|---|
| **Navigational** | Brand or product name | Homepage, product page, login | Near, but already yours |
| **Commercial investigation** | "best", "vs", "alternatives", "reviews" | Comparison, alternatives, review | Mid |
| **Transactional** | "buy", "pricing", "demo", "download" | Pricing, signup, product | Near |
| **Informational** | "how to", "what is", "why does" | Guide, explainer, docs | Far, but builds the audience |
| **Problem-aware** | Symptom, not solution ("reconciliation takes days") | Problem-led article, then product | Mid-far |

A site that only targets transactional queries rents its demand. A site that only publishes
informational content has an audience and no pipeline. The mix is a strategy decision.

## Building the query set

1. **Seed** from the product's jobs, not from the category's jargon.
2. **Expand** with a keyword tool, autocomplete, "people also ask", and the site's own search log.
3. **Harvest** competitor page titles and headings — they are someone's keyword research, published.
4. **Mine** paid search terms and Search Console queries if access exists; those are real.
5. **Deduplicate by intent**, not by string. "invoice reconciliation software" and "reconciliation
   tool for accountants" may be one page.

## Clustering

Group queries that one page can satisfy. The test: would a single answer serve all of them without
becoming incoherent?

| Signal | Same page | Different pages |
|---|---|---|
| Same intent class | Yes | No |
| Same object ("reconciliation") | Yes | — |
| Different object ("payroll") | — | Yes |
| One is a subtopic of the other | Often yes | If depth differs materially |
| Different audience ("for accountants" / "for founders") | — | Usually separate |

Name each cluster after its head query, and record the members. That mapping is the page plan.

## Priority scoring

Score, then argue with the score.

```
Priority = demand × intent_fit × achievability ÷ effort
```

| Factor | 1 | 5 |
|---|---|---|
| Demand | < 50/mo, unproven | > 2,000/mo with commercial intent |
| Intent fit | Informational, far from product | Transactional or problem-aware with a product answer |
| Achievability | Top 3 held by strong brands with deep pages | Weak or thin results, or no dedicated page |
| Effort | Needs original research or data | A page that can be written from existing material |

A cluster with demand 5 and achievability 1 is a content marketing project, not an SEO win. Say which.

## Cannibalisation

Two pages for one intent split signals and lose to a competitor with one.

Detect: same query appears in the top-10 for two URLs; titles overlap > 60%; one page links to the other
for the same term.

Resolve, in order of preference:

1. Merge into the stronger URL, redirect the weaker one.
2. Differentiate intent explicitly (one comparison, one how-to).
3. Canonicalise if the content is genuinely duplicate.

Never "just add more keywords" to both.

## Volume and difficulty, honestly

- Third-party volumes are modelled from clickstream and ad data; error grows as volume falls.
- A 20/mo estimate may be 0 or 200. Do not build a strategy on a single low-volume number.
- Difficulty scores are vendor-specific and not comparable across tools.
- The only trustworthy demand signals: Search Console impressions, paid search impression share, and
  the site's own search log.

Record the tool and date beside every number. See `standards/research.md`.
