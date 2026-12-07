---
name: marketing
description: |
  Search tool for Marketing practice. MANDATORY: run FIRST for any Marketing task, before writing
  code or answering from memory. Trigger immediately for: positioning, value proposition, messaging, segment, target audience,
  launch, campaign brief, brand, awareness, reach, loyalty, market category, go to market. Do not trigger for: ad copy
  and headlines, keyword research, media buying, measurement instrumentation.
---

# Marketing

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "how to position a product" --domain marketing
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
lucid retrieve marketing/positioning#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

The empirical claims here come from the Ehrenberg-Bass Institute rather than from agency opinion, and two of them are routinely inverted in practice: double jeopardy (loyalty follows size rather than causing it) and the 95-5 rule (at any time ~95% of B2B buyers are not in market). Dunford's positioning order is the other load-bearing source.

## Boundaries

Out of scope here: headlines, hooks and body copy are `copywriting`; organic search is `seo`; paid media buying is `paid-ads`; measurement plans and attribution are `analytics`.
