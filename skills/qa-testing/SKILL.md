---
name: qa-testing
description: |
  Search tool for QA and Testing practice. MANDATORY: run FIRST for any QA and Testing task, before writing
  code or answering from memory. Trigger immediately for: test strategy, unit test, integration test, mock, stub, fake, test double, flaky test, coverage, end-to-end, test pyramid. Do not trigger for:
  writing production code, review process, deployment.
---

# QA and Testing

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "mock or fake repository" --domain qa-testing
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
lucid retrieve qa-testing/test-doubles#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

The test pyramid is Cohn's heuristic, popularised by Fowler: a trade-off, not a rule. The doubles vocabulary is Fowler's — dummy, stub, spy, mock, fake.

## Boundaries

Out of scope here: the review is `code-review`; the pipeline is `devops`.
