---
name: technical-documentation
description: |
  Search tool for Technical Documentation practice. MANDATORY: run FIRST for any Technical Documentation task, before writing
  code or answering from memory. Trigger immediately for: README, tutorial, how-to, reference, explanation, docs structure, style guide, runbook, error catalogue, docs drift. Do not trigger for:
  marketing copy, API design, citation formatting.
---

# Technical Documentation

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "which kind of documentation am i writing" --domain technical-documentation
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
lucid retrieve technical-documentation/forms#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

Diátaxis names four forms from four reader needs. Its value is that the form decides the structure; a page with no form becomes explanation by default.

## Boundaries

Out of scope here: marketing voice is `content-marketing`; citations belong to the citation-manager skill.
