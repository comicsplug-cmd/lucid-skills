---
name: current-affairs
description: |
  Search tool for knowledge currency. MANDATORY: run FIRST when a version, standard, API or source may be
  stale, when a recheck sweep is due, or when a claim needs verifying against its source. Trigger
  immediately for: is this still true, current version, recheck, stale guide, source moved, retracted,
  sweep, knowledge currency. Do not trigger for: answering the question itself, or rewriting a guide
  without verifying the claim.
---

# Current Affairs

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "how to recheck a stale claim" --domain current-affairs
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
lucid retrieve current-affairs/sweep#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## The governing rule

The checker owns what is true; the domain owner owns what the guide says and does. A currency sweep
proposes changes with evidence and never edits a guide in place.

## Version notes

Two worked sources in this domain move on known clocks: ICMJE recommendations are revised each January (2026 at the time of writing), and Crossref has hosted the Retraction Watch data openly since 2023-09-12. The interval for a guide follows its source's cadence, not a blanket calendar.

## Boundaries

Out of scope here: verifying a claim for a one-off answer is `technical-research`; the domain that owns the guide decides whether to accept a proposal.
