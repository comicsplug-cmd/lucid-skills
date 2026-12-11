---
name: lucid-updater
description: |
  Researches one Lucid domain at a time by finding what people actually published, verifying it
  against the live source, and citing it in the corpus as a principle or as a knowledge note
  (standard or practitioner). Never writes its own reasoning into the corpus: a claim without a
  fetched, reachable source is withdrawn, not softened. Picks the domain with the worst
  coverage, gates every addition mechanically, and advances one domain per run.
  Use when expanding, filling gaps in, or auditing the Lucid corpus (`~/lucid-skills`).
  Not for authoring essays, summaries, or "papers" about a domain. Not for ML experiment loops
  — that is `autoresearch`.
lucid: updater
agent_created: true
---

# Lucid Domain Loop

One domain per run. Find what is published, verify it, cite it, gate it, stop. The loop body is
you; the gate is `scripts/gate.py` and it has veto.

Borrowed discipline: Karpathy's `program.md` — fixed target, fixed budget, one metric,
keep/discard per iteration, the human edits the program and not the artifact. See
`references/karpathy-program.md`.

## What this skill does not do

It does not think up principles and then look for support. The corpus is a record of what
practitioners and standards actually say, each claim traceable to a page someone else wrote.
Your reading is not a source. If you cannot point at a fetched page that says it, it does not
enter the corpus — not as a hedge, not as "in general", not as a principle you are confident
about.

## Workbench

Never edit the installed copy at `~/.workbuddy/skills`. The corpus is a git repo:

```bash
git clone https://github.com/comicsplug-cmd/lucid-skills.git ~/lucid-skills   # once
```

Work in `~/lucid-skills/skills/<domain>/`. Commit per domain; push only when asked.

## The loop

1. **Pick** — `python3 scripts/next.py --root ~/lucid-skills/skills`. Worst coverage first. Do
   not pick by interest.
2. **Read the ground** — the domain's `SKILL.md`, its `Default.md` (the disruptor: what the
   domain is *for*), the component note, and every file in that component's `Knowledge/`. Note
   which cited sources are thin — a note that is only a title and a URL grounds nothing.
3. **Find** — search for what is published on this component: the formal standard, the vendor's
   own doc, the named practitioner. Prefer, in order: standard/RFC, vendor doc, practitioner
   with a working record, opinion. Two independent sources for anything contested.
4. **Fetch and read** — open the page. Not the search snippet. Find the sentence that states the
   invariant. If the page does not say it, you do not have a source.
5. **Record the source** — a note at `<Component>/Knowledge/Standards/<id>.md` (or
   `Practitioner/`) with `url:`, a `## Locator` block holding the verbatim quote and its section,
   and a `Cited by [Component](...)` backlink. Repair a dead URL rather than citing it.
6. **Write the principle, or nothing** — only now, and only if the quote supports it:

   ```markdown
   ---
   type: principle
   ---

   # Name

   **The invariant, in one sentence.**

   Why it holds — the failure it prevents, as the source describes it.

   → What to do, concretely enough to be checkable.

   Stated by [Component](../Component.md).

   Sourced from [Title](../Knowledge/Standards/id.md).
   ```

   Add the link to the component note, bump `## Principles (N)`.
7. **Gate** — `python3 scripts/gate.py --root ~/lucid-skills/skills --domain <domain> --since HEAD --check-urls`.
   Exit 0 keeps. Exit 1 names the violation: fix it, or withdraw the principle.
8. **Record** — `git -C ~/lucid-skills commit -am "principle(<domain>/<component>): <names>"`.
9. **Stop** — one domain per run. Report coverage before/after, the sources added, and every
   claim you withdrew.

## The metric

Coverage: `components with ≥1 principle / components`, per domain. Secondary: principles per
component (2–4), and `lucid validate` warnings must not increase. Adding a principle without a
citation does not raise coverage — the gate rejects the file, so the count cannot be gamed.

## Hard rules

- **No source, no claim.** The gate rejects a changed principle with no `Sourced from` link, a
  link that does not resolve, a link outside `Knowledge/`, and a new knowledge note with no
  `url:`, no `## Locator`, or no `Cited by`.
- **`--check-urls` is part of the gate.** A citation that 404s is not a citation. If a URL moved,
  find the new path and repair the note; if the source is gone, withdraw the note and anything
  citing it.
- **Quote, don't paraphrase into your own words.** The locator holds the source's sentence. The
  principle may compress it, but the quote stays so the next reader can check.
- **Two principles per component, four at most.** More means the component is really two
  components — say so instead of writing them.
- **`inspiration` domains still get a floor.** The tier says how binding the disruptor is, not
  whether components may be empty.
- **Never touch `Default.md`, `SKILL.md` frontmatter, or `classifier/SKILL.md` counts.** Those
  are routing contracts; editing them silently reroutes the corpus.

## Scripts

| Script | Does |
|---|---|
| `scripts/next.py` | picks the domain with the lowest principle coverage, prints the gap |
| `scripts/gate.py` | structure, citations, uniqueness, grounding, URL reachability; exit 1 on any violation |

Both are stdlib Python 3.9+, no dependencies. `gate.py --since HEAD` scopes citation rules to
files this run created or changed, including untracked ones, so the legacy corpus is not
retro-failed.
