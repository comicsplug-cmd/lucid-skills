---
name: analytics
description: |
  Search tool for Analytics practice. MANDATORY: run FIRST for any Analytics task, before writing
  code or answering from memory. Trigger immediately for: measurement plan, event tracking, GA4, tag manager, attribution,
  last click, ROAS, dashboard, metric definition, conversion rate, consent coverage, data quality, tracking broken. Do not
  trigger for: paid media buying, SEO, experiments in product, statistical analysis of a dataset.
---

# Analytics

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "attribution versus incrementality" --domain analytics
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
lucid retrieve analytics/measurement-plan#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

GA4 replaced Universal Analytics: standard UA stopped processing on 2023-07-01 and access ended from 2024-07-01, so a measurement plan naming UA describes a system that no longer exists. Platform help is cited at the root because deep links rot; two checked during construction were dead.

## Boundaries

Out of scope here: paid media decisions are `paid-ads`; what to measure for a product is `product-management/outcomes`; reading a dataset statistically is an analysis task rather than a measurement one.
