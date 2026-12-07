---
name: paid-ads
description: |
  Search tool for Paid Advertising practice. MANDATORY: run FIRST for any Paid Advertising task, before writing
  code or answering from memory. Trigger immediately for: Google Ads, Meta ads, campaign structure, ad set, targeting,
  bid strategy, CPA, ROAS, learning phase, ad creative, budget pacing, incrementality, ad auction. Do not trigger for:
  organic search, SEO, copywriting headlines alone, general marketing strategy.
---

# Paid Advertising

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "campaign budget constrained vs inefficient" --domain paid-ads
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
lucid retrieve paid-ads/bidding#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

Platform specifics are the shortest-lived part of this domain, so the guides carry the durable structure and cite platform help pages at their roots. Two Google Ads bidding deep links checked during research had been removed; the source is recorded at https://support.google.com/google-ads/ instead of a link that will rot again.

## Boundaries

Out of scope here: organic search is `seo`; what the ad says at the sentence level is `copywriting`; measurement plans and event schemas are `analytics`.
