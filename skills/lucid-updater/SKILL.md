---
name: lucid-updater
description: |
  Updates one whole Lucid domain per run: every empty component in that domain is researched in a
  single pass, by finding what people actually published, verifying it against the live source,
  and citing it in the corpus as a principle or as a knowledge note (standard or practitioner).
  Never writes its own reasoning into the corpus: a claim without a fetched, reachable source is
  withdrawn, not softened. Picks the domain with the worst coverage, gates the pass once, commits
  once, and stops. The unit is the domain, never the component.
  Use when expanding, filling gaps in, or auditing the Lucid corpus (`~/lucid-skills`).
  Not for authoring essays, summaries, or "papers" about a domain. Not for ML experiment loops
  — that is `autoresearch`.
lucid: updater
agent_created: true
---

# Lucid Updater

One domain per run, all of its empty components in one pass. Find what is published, verify it,
cite it, gate the whole domain once, commit once, stop. The loop body is you; the gate is
`scripts/gate.py` and it has veto.

The unit matters: a component is not a run. Opening a domain, filling two of its seven empty
components, gating, and stopping leaves the domain half-researched and the next run re-reading
the same ground. Take the domain, finish it, then leave.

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
   not pick by interest. The domain it prints is the whole run's scope.
2. **Read the ground** — the domain's `SKILL.md`, its `Default.md`, and the component notes plus
   `Knowledge/` of every component the pass will touch. Note which cited sources are thin — a
   note that is only a title and a URL grounds nothing.
3. **For each empty component, in one pass** — repeat steps 3–6 below inside this run. Do not
   gate, commit, or stop between components; the pass is atomic per domain.
4. **Find** — search for what is published on the component: the formal standard, the vendor's
   own doc, the named practitioner. Prefer, in order: standard/RFC, vendor doc, practitioner
   with a working record, opinion. Two independent sources for anything contested.
5. **Fetch and read** — open the page. Not the search snippet. Find the sentence that states the
   invariant. If the page does not say it, you do not have a source.
6. **Record the source** — a note at `<Component>/Knowledge/Standards/<id>.md` (or
   `Practitioner/`) with `url:`, a `## Locator` block holding the verbatim quote and its section,
   and a `Cited by [Component](...)` backlink. Repair a dead URL rather than citing it.
7. **Write the principle, or nothing** — only now, and only if the quote supports it:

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
8. **Gate the domain once** — `python3 scripts/gate.py --root ~/lucid-skills/skills --domain <domain> --since HEAD --check-urls`.
   Exit 0 keeps the whole pass. Exit 1 names the violation: fix it, or withdraw the claim. A
   domain that cannot reach keep is committed as nothing, not as a partial.
9. **Record** — one commit for the domain:
   `git -C ~/lucid-skills commit -am "principles(<domain>): <components filled>"`.
10. **Stop** — one domain per run. Report coverage before/after, the sources added, and every
    claim you withdrew. Then hand back; the next run takes the next domain.

## Reading the disruptor

`Default.md` is a three-move test, and it applies to what you are about to write, not only to
what the user is about to build:

1. The **first** answer is the average of the craft — the thing every text on this subject says.
   If a candidate principle could have been written without opening a source, it is this.
2. The **second** answer is the reflex opposite, and it is a default too. It reads like
   independent thought and is just the average inverted — equally portable to any project.
3. Only the **third** answer is worth a principle: it comes from a fact of this case, which for
   this corpus means a named source that says something specific, not something generally true.

A principle that survives only the first two moves is padding with a citation attached. That is
why the gate demands a locator quote and not just a URL.

## Acquisition rules

This corpus is a small, specific library, so it is catalogued by library rules. A record is a
**work**, never a publisher.

| Rule | What it means here |
|---|---|
| **Identify the item** | The URL must name a specific work: an article, a spec, a book, a talk. A site root is a publisher, not a holding. |
| **Provenance** | `url:` plus a `## Locator` quote from that page, with the section named. Verified, not remembered. |
| **Authority** | `Standards/` holds official documentation — what the component is capable of and how it is meant to be used: a spec, an RFC, the vendor's own doc. `Practitioner/` holds unofficial documentation — a named practitioner describing what worked or what to avoid. |
| **Currency** | A version-pinned or dated source beats a living page. Repair a moved URL; withdraw a withdrawn work. |
| **Uniqueness** | One record per work. Two components citing the same work are two links to one record, not two records. |
| **No accession without identification** | If the work cannot be named, the shelf stays empty. An empty component is honest; a publisher-level citation is a false holding. |

`level:` in a practitioner note records which kind it is:

- `level: work` — a specific work, quotable.
- `level: publisher` — a site root that was never resolved to a work. Legacy debt, counted not
  hidden; the gate refuses to accept a **new** one.

Standards with no official documentation do not exist and are not invented. Leave the component
without a standard and say so.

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
- **Never touch `Default.md` or `SKILL.md` frontmatter.** Those are routing contracts
  (the CLI routes from the descriptions); editing them silently reroutes the corpus.

## Scripts

| Script | Does |
|---|---|
| `scripts/next.py` | picks the domain with the lowest principle coverage, prints the gap |
| `scripts/gate.py` | structure, citations, uniqueness, grounding, URL reachability; exit 1 on any violation |

Both are stdlib Python 3.9+, no dependencies. `gate.py --since HEAD` scopes citation rules to
files this run created or changed, including untracked ones, so the legacy corpus is not
retro-failed.
