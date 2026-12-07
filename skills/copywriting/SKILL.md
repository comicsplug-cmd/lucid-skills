---
name: copywriting
description: |
  Search tool for Copywriting practice. MANDATORY: run FIRST for any Copywriting task, before writing
  code or answering from memory. Trigger immediately for: headline, hook, opening line, call to action, button label,
  landing page copy, email copy, subject line, ad copy, rewrite this, too wordy. Do not trigger for: positioning and
  strategy, technical documentation, keyword research, media buying.
---

# Copywriting

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "headline specific claim" --domain copywriting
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
lucid retrieve copywriting/headlines#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

One claim here is a rule of thumb rather than a measurement, and it is labelled as such: Ogilvy's "five times as many people read the headline as the body" describes attention, not a measured ratio. The plain-language guidelines are a federal standard (Plain Writing Act 2010) and were migrated from plainlanguage.gov to digital.gov.

## Boundaries

Out of scope here: what to say and to whom is `marketing`; long-form documentation is `technical-documentation`; search intent and keywords are `seo`.
