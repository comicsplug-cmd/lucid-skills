---
name: ux
description: |
  Search tool for UX Design practice. MANDATORY: run FIRST for any UX Design task, before writing
  code or answering from memory. Trigger immediately for: user interview, usability test, how many users, card sort,
  navigation structure, information architecture, user flow, error message, journey map, drop-off, task success. Do not
  trigger for: visual styling, accessibility conformance, implementation.
---

# UX

Search and retrieve the standard before you write the code or the answer, rather than
improvising from one piece of training data.

## Primary workflow

### 1. Search

```sh
lucid search "how many users usability test" --domain ux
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
lucid retrieve ux/usability#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

The sample-size numbers are method-specific and routinely conflated: 5 participants per usability round (each surfaces ~31% of problems, so five find ~85% of that round's), 15 for a card sort. The 5 is not "five users is enough" in general.

## Boundaries

Out of scope here: visual hierarchy, typography, colour and components are `ui`; what to build and whether it worked is `product-management`; WCAG conformance is `web`.
