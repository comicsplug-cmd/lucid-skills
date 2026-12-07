---
id: version-check
component: version-check
domain: technical-research
summary: Every version claim needs a date and an identifier, because the answer changes under you.
load_when: A version, edition, revision, EOL date, or "current" status is about to be stated — "is this still the current version".
sources: [icmje, crossref-retraction]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like

A version claim carries three things: the identifier as published, the date you checked, and where
you checked it. Without the date the claim is a rumour with a version number.

## How to

1. **Read the identifier exactly.** `2.2` and `2.2.0` are different releases. `2020-12` is a revision
   date, not a version. `Edition 2 (2022)` is not `2011`.
2. **Check the status, not just the number.** Standards move through draft, candidate, recommendation,
   retired. A working draft cannot be cited as a standard even if it is the only document that
   answers the question.
3. **Distinguish latest from supported.** The newest release and the version you should use are often
   different. Check the support matrix and the EOL calendar separately.
4. **Find the changelog, not the marketing page.** Release notes say what changed and when; a landing
   page says what is exciting and is edited silently.
5. **Pin the claim to a date in the text.** "As of 2026-12" ages honestly; "currently" becomes false
   without anyone editing it.
6. **Record it where it will be rechecked.** In a corpus like this, `verified` and `recheck_by` in the
   frontmatter; in a document, a footnote with the access date.

## Worked example

A guide needs to state the oldest runtime a library still supports.

- Wrong: "it supports Node 18" — true once, stale now, and because the claim carries no date the
  error is invisible.
- Checked: the release notes for the current major version list the supported range, and the previous
  major's notes list a different one.
- Right: "v5.0 (released 2026-03) requires Node 20.19+; v4.x supported Node 18 (checked 2026-12-06)."

The date in parentheses is the part that makes the claim auditable, and the version pair is what a
reader actually needs — the answer differs by major.

## Variations

- **Standards bodies** — ISO/IEC/IEEE 42010 is Edition 2 (2022), which supersedes the 2011 edition.
  Cite the edition and year together; the number alone is ambiguous.
- **Annual revisions** — ICMJE recommendations are revised yearly (January 2026 at the time of
  writing). Cite the year or the citation is meaningless.
- **Retractions** — a paper's status can change after publication. Crossref hosts the Retraction Watch
  data (~50k records combined, open since 2023), so "is this retracted" is a checkable question
  rather than an assumption.
- **Language and browser features** — check Baseline before claiming availability; a feature in a
  spec is not a feature in the browser your user has.

## Signals you got it wrong

- The claim says "currently" and nothing else.
- You cited a draft as if it were published.
- Your version number has no source and no date.
- Someone asks "as of when" and the answer is not in the document.
