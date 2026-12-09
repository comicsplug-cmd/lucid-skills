---
id: keywords
component: keywords
domain: seo
summary: Cluster by intent, then decide per cluster whether you can win it.
load_when: Building a keyword list, or deciding what content to write next — "what should I write about".
bends_when: the site has no history in the cluster — winnability is a guess about a competitor's spend, not a judgement from evidence
sources: [essentials, helpful, ahrefs-keywords]
verified: 2026-12-07
recheck_by: 2027-12-07
---

## Principles

**A tool only sees words people already search.** It cannot report the vocabulary a buyer uses before the category has a name, so the list must start with the product's own words. → Begin from the vocabulary of the buyer's problem.

**Queries share a page by intent, not by string.** Different phrasings asking the same thing belong to one page, and splitting them creates pages that compete. → Cluster by intent and check the results page.

**Winnability is visible in the results page.** The sites currently ranking are the ones you must beat, so a list without that view is a guess about effort. → Look at the results before deciding to write.

**A list without decisions is an artefact, not a plan.** The value lies in the write, improve or skip recorded against each cluster. → Record the decision and the reason.

## What good looks like

Queries grouped into clusters that share an intent and therefore a page, each sized by real demand,
with a decision per cluster: write, improve, or leave alone.

## How to

1. **Start from the product's vocabulary, not a tool's.** What does the buyer call this problem before
   they know your category exists. Tools only report words people already search.
2. **Cluster by intent, not by string.** "close the books faster", "month end close checklist" and
   "reduce close time" may be one page or three, and the results page tells you which.
3. **Size demand in aggregate.** Long-tail queries look worthless and sum to something real; judge the
   cluster, not the phrase.
4. **Judge winnability honestly.** The results page shows who you must beat. If the top five are the
   vendor's own docs and two institutions, a new page is not the play — a different intent is.
5. **Map one cluster to one URL.** Existing pages come first: improving a page that already ranks on
   page two is usually cheaper than a new one.
6. **Record the decision.** Write, improve, or skip, with the reason. A keyword spreadsheet without
   decisions becomes an annual artefact nobody uses.
7. **Treat difficulty as a planning signal, not a filter.** Ahrefs defines KD from the unique sites linking
   to the top-10 results, not the links needed for #1, and warns that a KD 0-10 filter misses high-value
   topics.

## Worked example

```
Cluster: netSuite month-end close  (intent: informational)

  netSuite month end close           480/mo
  netSuite close checklist           210/mo
  netSuite close automation          170/mo
  ------------------------------------------------
  cluster total                     ~950/mo

Results page: vendor docs, one accountancy firm, one comparison.
Decision: write the checklist page — the vendor serves that intent
          badly and it leads to our product.

Skipped: "netSuite close automation" — vendor-owned and transactional;
         we would be a worse result.
```

Recording the skip matters as much as the write.

## Variations

- **New categories** — nobody searches for a category that does not exist yet. Content here is demand
  creation, which is `marketing`, not SEO.
- **Branded queries** — track them, do not target them. Growth there is a brand metric.
- **Programmatic pages** — only where each page has genuinely distinct data; near-duplicates are a
  spam-policy risk.
- **Low-volume B2B** — 20 searches a month from the right five companies beats 2,000 from students.

## Where this bends

Assumes winnability can be judged. With no ranking history that judgement is a guess about someone else's
spend; start where you already earn impressions. `ahrefs-keywords`

## Signals you got it wrong

- The list has 4,000 rows and no decisions.
- Every cluster maps to a new URL, including ones that duplicate existing pages.
- The targets are all head terms owned by the market leader.
- The content plan was written before anyone looked at a results page.
