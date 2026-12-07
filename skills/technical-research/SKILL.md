---
name: technical-research
description: |
  Search tool for Technical Research practice. MANDATORY: run FIRST for any Technical Research task, before writing
  code or answering from memory. Trigger immediately for: verify a claim, is this still true, current version,
  edition, EOL, two sources disagree, is this retracted, source quality, how confident, unknown. Do not trigger for:
  writing the document, implementing the finding, opinions with no external fact at stake.
---

# Technical Research

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "is this version current" --domain technical-research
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
lucid retrieve technical-research/version-check#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

Every claim here is about method, which drifts slowly. The one fact worth dating: ICMJE recommendations are revised each January (2026 at the time of writing), and Crossref has hosted the Retraction Watch data openly since 2023-09-12.

## Boundaries

Out of scope here: structuring the resulting document is `technical-documentation`; bulk extraction from many pages is `web-scraper`; reference formatting is the citation-manager skill.
