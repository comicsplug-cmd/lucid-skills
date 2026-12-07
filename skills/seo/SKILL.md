---
name: seo
description: |
  Search tool for SEO practice. MANDATORY: run FIRST for any SEO task, before writing code or answering
  from memory. Trigger immediately for: ranking, organic traffic, search intent, keyword research, title tag, meta
  description, indexing, crawl, sitemap, canonical, Core Web Vitals, content plan, not indexed, site migration. Do not
  trigger for: paid media, social, ad copy, general web performance.
---

# SEO

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "match page type to search intent" --domain seo
```

`components.tsv` lists what this domain covers, one row per component. Name the component the
task is in, and pass it with `--component`: a component is a filing cabinet inside this skill, not a
skill of its own, so the search still runs in the domain you already loaded. `lucid components
<domain>` prints which components have a guide and which are still empty.

Two to five words, naming the technique rather than the situation. The hits carry the guide in
the id, so the search routes as well as retrieves.

When the request arrived as a symptom rather than a technique — "it charged my customer twice" —
run `lucid symptoms "<the symptom>"` first. It matches only the guides' trigger conditions, so it
is precise, and it is the only search that works before the mechanism has a name.

### 2. Retrieve

```sh
lucid retrieve seo/intent#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

Two names changed and most tutorials still use the old ones: Google's Webmaster Guidelines are now Search Essentials (technical requirements, spam policies, best practices), and INP replaced FID as the responsiveness metric on 2024-03-12. Google states plainly that meeting every requirement does not guarantee crawling, indexing or serving.

## Boundaries

Out of scope here: paid search is `paid-ads`; what to say and to whom is `marketing`; the copy itself is `copywriting`; rendering strategy and general performance are `web`.
