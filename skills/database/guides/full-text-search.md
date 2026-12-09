---
id: full-text-search
component: search
domain: database
summary: Separate the search index from the B-tree, and rank by what the searcher meant rather than by what matched.
load_when: Adding search to a product — "users search for 'red shoes' and get everything with 'red' or 'shoes' in the title".
bends_when: the catalogue is multi-language — one configuration stems every row and half the corpus matches nothing
sources: [pg-docs, brentozar]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A substring scan is not a search index.** `LIKE '%term%'` cannot rank and cannot use a B-tree, so it reads the whole table and returns whatever order it finds. → Build a lexeme index for the text fields that matter.

**A query the user typed is not a query string.** Apostrophes and operators in the input turn a concatenated `tsquery` into a syntax error or an injection surface. → Parse input into the query with a search parser.

**Ranking is a business decision disguised as a score.** Text relevance puts a decade-old perfect match above today's good one. → Rank on text and then break ties with recency or popularity.

**A stemmer is a claim about one language.** One configuration applied to a mixed catalogue stems one set of rows correctly and leaves the rest matching nothing. → Choose the configuration per row where the corpus is multi-language.

**Approximate matching needs its own index.** Trigram similarity answers partial words and typos that lexeme matching cannot. → Add it for the failure cases rather than asking the full-text index to do both.

## What good looks like

Search has its own index, a ranking that puts the most relevant row first, and a query syntax the user's input is parsed into rather than concatenated. A typo returns suggestions instead of nothing.

## How to

1. Keep it separate from B-tree indexing. `WHERE title LIKE '%red%'` cannot use an index and cannot rank; a full-text index stores lexemes, not substrings.
2. Build a `tsvector` from the fields that matter, with weights: title above body above tags. Store it in a generated column and index it — recomputing at query time is the slow version.
3. Parse the user's input into a `tsquery` with `websearch_to_tsquery`, which understands quoted phrases, `or` and negation. Concatenating `&` between words produces a syntax error on the first apostrophe.
4. Rank with `ts_rank_cd` and then break ties with something business-meaningful — recency, popularity, price. Pure text rank puts an old perfect match above a new good one.
5. Add trigram (`pg_trgm`) for the substring and fuzzy cases: partial words, misspellings, product codes. GIN on trigrams answers "did you mean" cheaply.
6. Handle language: the text search configuration sets stemming and stop words. An English configuration on German content stems nothing useful.
7. Reindex on a schedule or on write, and measure recall on a fixed query set. Search quality is a number, not an opinion.

## Worked example

```sql
ALTER TABLE doc ADD COLUMN search tsvector
  GENERATED ALWAYS AS (setweight(to_tsvector('english', title), 'A') ||
                       setweight(to_tsvector('english', body), 'B')) STORED;
CREATE INDEX ON doc USING gin (search);

SELECT id FROM doc
WHERE search @@ websearch_to_tsquery('english', $1)
ORDER BY ts_rank_cd(search, websearch_to_tsquery('english', $1)) DESC
LIMIT 20;
```

## Variations

- **Vector search** for semantic similarity is a second index, not a replacement; hybrid ranking beats either alone.
- **External engines** (OpenSearch, Meilisearch) buy faceting and typo tolerance at the cost of a sync pipeline that can drift.
- **Faceted counts** need a separate aggregation pass; computing them per keystroke is where search gets slow.
- **Multi-language content** needs a configuration per row, not per column, or a mixed catalogue stems incorrectly.

## Where this bends

Assumes one language. One configuration stems every row, and half a multi-language corpus matches nothing. `pg-docs`

## Signals you got it wrong

- `LIKE '%term%'` on a large table, and a query plan showing a sequential scan.
- The user's input concatenated into a `tsquery` string.
- Ranked by `ts_rank` alone, so the top result is a 2019 document.
- No trigram index, so every typo returns zero results.
- Search quality discussed only in anecdotes.
