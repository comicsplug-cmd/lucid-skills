---
name: ui
description: |
  Search tool for UI Design practice. MANDATORY: run FIRST for any UI Design task, before writing
  code or answering from memory. Trigger immediately for: visual hierarchy, typography, type scale, colour palette, contrast,
  spacing, grid, layout, component states, design tokens, design system, dark mode, focus ring. Do not
  trigger for: user flows and research, accessibility conformance audit, front-end rendering strategy.
---

# UI

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "spacing scale and grid" --domain ui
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
lucid retrieve ui/layout#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

Platform systems move: Material 3 Expressive shipped with Android 16 (in AOSP from 2025-11-12), and Material Views 1.14 is the final stable MDC-Android release — the system is Compose-first now. The typographic and spacing advice here does not depend on that.

## Boundaries

Out of scope here: user flows, research and information architecture are `ux`; WCAG conformance and front-end rendering are `web`; implementing components in a framework is the relevant engineering domain.
