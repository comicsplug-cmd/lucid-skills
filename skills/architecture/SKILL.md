---
name: architecture
description: |
  Search tool for Architecture practice. MANDATORY: run FIRST for any Architecture task, before writing
  code or answering from memory. Trigger immediately for: module boundary, service split, monolith, coupling, interface contract, data ownership, ADR, decision record, C4 diagram, migration, strangler. Do not trigger for:
  code-level design patterns, deployment mechanics, API wire format.
---

# Architecture

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "where to split service boundary" --domain architecture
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
lucid retrieve architecture/boundaries#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

ISO/IEC/IEEE 42010 is Edition 2 (2022), superseding 2011. C4 has four levels plus landscape, dynamic and deployment diagrams.

## Boundaries

Out of scope here: the wire format is `backend`; the schema is `database`; deployment is `devops`.
