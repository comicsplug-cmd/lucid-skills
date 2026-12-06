---
name: lucid
scope: The entry point for every domain in this package.
description: |
  How-to guidance and current standards for engineering and go-to-market work, in one
  corpus of domains: backend APIs, security, web, database, devops, architecture, code
  review, testing, AI engineering, mobile, UI and UX, product, technical writing and
  research, and the marketing family (strategy, research, brand, SEO, content, ads, social,
  analytics). Use for any task where the correct approach, a current spec version, or a
  standard to cite matters — before writing code, a document, or a campaign, and whenever
  a version, status code, or normative rule is in question.
---

# Lucid Skills

One corpus, many domains. Do not guess from training data — the corpus is small, local, and
carries dates and sources that memory does not.

## Route

```sh
lucid domains                      # domain, guide count, scope — the real inventory
lucid search "canary abort signal" # ranked sections across every domain
lucid retrieve devops/rollout#how-to
```

1. **Search first.** One query, two to five words, naming the technique rather than the
   situation: `"composite index column order"`, not `"my query is slow"`. The hits carry
   the domain in the id, so the search routes as well as retrieves.
2. **Widen only if needed.** Hits spanning several domains, or an empty result, means the
   question is domain-level: run `lucid domains`, then `lucid retrieve domain/<name>` for
   that domain's brief — what it covers, and what has drifted recently.
3. **Read one section, not a guide.** Section ids are `domain/guide#section`; the section
   answers the question at a tenth of the cost of the guide.
4. **Trust the inventory over this page.** `lucid domains` lists what exists. A domain named
   here but absent there has not been built yet — say so rather than improvising.

## When the answer depends on a version

Each domain brief records what has recently changed and how fast it drifts. Read it before
citing a spec revision, a protocol version, or a standard's edition — the corpus is checked
against sources, and `lucid stale` lists guides whose recheck date has passed.

## Citing

Guides cite `rfc`, `standard`, `vendor` and `practitioner` sources in `domains/<d>/sources.tsv`
with a status and an access date. Quote a standard by chapter rather than paraphrasing it;
a paraphrase drifts from the standard and loses its authority.
