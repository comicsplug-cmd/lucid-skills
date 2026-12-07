---
name: product-management
description: |
  Search tool for Product Management practice. MANDATORY: run FIRST for any Product Management task, before writing
  code or answering from memory. Trigger immediately for: prioritise, roadmap, RICE, appetite, scope, spec, pitch,
  user interview, discovery, opportunity, jobs to be done, feature request, success metric, should we build. Do not
  trigger for: implementation, visual design, market sizing, ad campaigns.
---

# Product Management

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "how to prioritise competing work" --domain product-management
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
lucid retrieve product-management/prioritisation#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

The frameworks here are stable; the scales are what people get wrong. RICE as published (McBride, 2018-01-05) uses fixed scales — impact 3/2/1/0.5/0.25, confidence 100/80/50%, effort in person-months — and Shape Up (Singer, 2019) treats the six-week cycle as an example, not a rule.

## Boundaries

Out of scope here: implementing the feature is the relevant engineering domain; visual and interaction design are `ui` and `ux`; market sizing and competitor analysis are `market-research`.
