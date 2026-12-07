---
name: web
description: |
  Search tool for Web practice. MANDATORY: run FIRST for any Web task, before writing
  code or answering from memory. Trigger immediately for: SSR, SSG, hydration, client state, Core Web Vitals, LCP, INP, accessibility, WCAG, focus, routing. Do not trigger for:
  a named CSS property or browser API, backend contracts, native apps.
---

# Web

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "hydration mismatch" --domain web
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
lucid retrieve web/hydration#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

WCAG 2.2 is a W3C Recommendation; WCAG 3.0 is a Working Draft and cannot be cited as a standard. Check Baseline before relying on a feature.

## Boundaries

Out of scope here: a named platform API belongs to `modern-web-guidance`; the API contract is `backend`.
