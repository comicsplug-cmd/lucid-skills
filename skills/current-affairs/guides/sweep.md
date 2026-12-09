---
id: sweep
component: sweep
domain: current-affairs
summary: Run a scheduled pass over dated claims; do not wait for someone to notice a wrong answer.
load_when: A recheck sweep is due, or a version-sensitive claim has not been checked — "what's out of date".
bends_when: the corpus is large and the sweep is manual — the pass becomes a sample, chosen by whoever is free
sources: [icmje, crossref, changelog, retraction-watch]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**A sweep from memory misses the guides that quietly rotted.** Recollection favours the domains that feel stale, not the ones that are. → Generate the due list from metadata.

**An unchanged verdict is evidence.** Recording only changes gives no proof that the rest was read. → Record the check date even when nothing moved.

**A manual pass over a large corpus is a sample, not a census.** Whoever happens to be free chooses it, which makes the result unreproducible. → Use a defined frame and probability-based selection.

## What good looks like

Every claim carrying a date has a next check date, the due list is generated from metadata, and the pass
produces proposals — not silent edits to the guides.

## How to

1. **Work from metadata, not memory.** `lucid stale` lists guides whose `recheck_by` has passed. A list
   compiled by remembering which domains feel old misses the ones that quietly rotted.
2. **Check the load-bearing claim first.** Each guide has one or two facts that would make it wrong if
   stale — a version, a status, a number. Check those against the source before reading the rest.
3. **Open the source, do not search for its summary.** Two secondary sources repeating a claim is one
   source. Go to the specification, the registry, the release notes.
4. **Record the check date even when nothing changed.** An unchanged verdict is information; it is how
   you know the claim survived a particular date.
5. **Write a proposal for anything that changes.** The guide's owner accepts it. Editing directly while
   sweeping means the same pass both finds and grades its own work.
6. **Flag sources that moved.** Crossref opened the Retraction Watch data in 2023 and later moved the
   full dataset to GitLab; a link that still resolves to a stale landing page is a finding.

## Worked example

```
Sweep 2026-12-07
  due: 4 guides
  checked: 4
  unchanged: 3 (verified date advanced)
  proposed: 1 — devops/platform target, API 35 -> 36

Proposal field "evidence" contains the exact sentence from the
Play page and the effective date, not a paraphrase.
```

The unchanged three matter: a sweep that only reports changes gives no evidence that the rest was read.

## Variations

- **Annual sources** — ICMJE revises each January, so a December check is not the same as a February one.
  Align the recheck date to the source's cadence where one exists.
- **Event-driven** — a major release or a retraction justifies an out-of-cycle check of affected guides.
- **Small corpora** — a full sweep is cheap. Do all due guides rather than sampling; sampling misses the
  one that moved.
- **No due guides** — record that the sweep ran and found none. Absence of work is not absence of the sweep.

## Where this bends

Assumes the sweep can be exhaustive. On a large corpus a manual pass becomes a sample chosen by whoever is free. `changelog`

## Signals you got it wrong

- A stale claim was found by a user before a sweep.
- The sweep edited guides in place.
- The proposal has no source URL and no access date.
- Nothing records that a guide was checked and found current.
