# Maintenance

## Why documentation rots

Documentation decays because nothing fails when it is wrong. Code has tests; prose has readers who
silently give up. Three mechanisms prevent rot, and all three are organizational, not editorial.

## 1. Ownership

Every document names an owner — a person, not a team. The owner is responsible for it being true, not for
writing every word.

```markdown
<!-- owner: @name · reviewed: 2026-12-03 · next review: 2027-06-03 -->
```

An unowned document is unmaintained by definition, however good it currently is.

## 2. Review dates

- **Review cadence by volatility**: runbooks quarterly, architecture documents every six months,
  tutorials on every major release.
- **A past-due review date is a signal, not a failure.** It tells a reader how much to trust the page.
- **Reviewing means executing**, not reading. Run the commands in the tutorial. If they fail, the page
  is wrong.

## 3. Docs as code

- Documentation lives in the repository, in the same review flow as code.
- A change to behavior includes the documentation change, in the same commit.
- A documentation-only change gets the same review, at a lighter weight.
- Broken links fail the build (`tests/validate_system.py` in this repository does exactly that).

Documentation in a separate wiki drifts within a quarter, because the code review that should have
updated it never sees it.

## Duplication

The single largest source of stale documentation is the second copy.

| Situation | Do |
|---|---|
| The same setup steps in three READMEs | One canonical doc, linked from the others |
| API details in a guide and a reference | Reference is canonical; the guide links to it |
| Architecture described in an ADR and an overview | ADR records the decision; overview links to it |
| Onboarding steps in a wiki and a README | README wins; delete the wiki page |

When you find a duplicate, decide which copy is canonical and delete the other. Merging them produces a
third version that is also wrong.

## When to delete

Delete rather than fix when:

- The feature it describes no longer exists.
- It describes a superseded architecture and no reader needs the history (ADRs cover history properly).
- It is a stub that has been empty for a release cycle.
- It is a duplicate and another copy is canonical.
- Nobody can name its owner.

A document describing a removed feature is worse than nothing: it is a trap with a table of contents, and
it costs a reader an afternoon before they discover it.

## Auditing an existing docs set

1. **Inventory** — list every document with its owner, last-modified date, and inbound links.
2. **Classify** by type (tutorial / how-to / reference / explanation). Anything that is a mixture is a
   split candidate.
3. **Test the tutorials.** Run them. This finds more problems than reading ever will.
4. **Check links** and delete or redirect the dead ones.
5. **Find the orphans** — documents nothing links to. They are either unfindable or unnecessary.
6. **Delete** per the rules above. An audit that only adds is not an audit.

## Measuring

Useful signals, in order of value:

- Support questions that a document should have answered (the strongest signal).
- Tutorial completion: do readers get to the end, or do they drop at step 3?
- Search queries with no result.
- Link rot count.
- Documents past their review date.

Page views measure curiosity, not usefulness. A page everyone opens and nobody finishes is a failure with
good traffic.
