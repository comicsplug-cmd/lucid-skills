---
id: version-check
component: version-check
domain: technical-research
summary: Every version claim needs a date and an identifier, because the answer changes under you.
load_when: A version, edition, revision, EOL date, or "current" status is about to be stated — "is this still the current version".
bends_when: the claim is about a behaviour with no version number — an undated observation of a live system cannot be rechecked at all
sources: [icmje, crossref-retraction, sift]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A version claim is three facts: identifier, check date, and place.** Remove any one of them and the claim cannot be audited later. → Record all three where the claim is written.

**"Current" is a function of a date.** The word becomes false the moment the source moves, and nothing in the text records when it was true. → Write "as of YYYY-MM" in place of it.

**A behaviour without a version has no handle to recheck.** An undated observation of a live system cannot be pinned to the state that produced it. → Give the observation a date and a scope.

## What good looks like

A version claim carries three things: the identifier as published, the date you checked, and where
you checked it. Without the date the claim is a rumour with a version number.

## How to

1. **Read the identifier exactly.** `2.2` and `2.2.0` are different releases. `2020-12` is a revision
   date, not a version. `Edition 2 (2022)` is not `2011`.
2. **Check the status, not just the number.** Standards move through draft, candidate, recommendation,
   retired. A working draft cannot be cited as a standard even when it is the only document that
   answers.
3. **Distinguish latest from supported.** The newest release and the version you should use are often
   different. Check the support matrix and the EOL calendar separately.
4. **Find the changelog, not the marketing page.** Release notes say what changed and when; a landing
   page says what is exciting and is edited silently.
5. **Pin the claim to a date in the text.** "As of 2026-12" ages honestly; "currently" becomes false
   without anyone editing it.
6. **Record it where it will be rechecked:** `verified` and `recheck_by` in frontmatter, a footnote with
   the access date in a document.

## Worked example

A guide needs to state the oldest runtime a library still supports.

- Wrong: "it supports Node 18" — true once, stale now, and with no date the error is invisible.
- Checked: the current major's release notes list the supported range; the previous major's list a
  different one.
- Right: "v5.0 (released 2026-03) requires Node 20.19+; v4.x supported Node 18 (checked 2026-12-06)."

The date makes the claim auditable; the version pair is what a reader needs, because the answer
changes by major.

## Variations

- **Standards bodies** — ISO/IEC/IEEE 42010 is Edition 2 (2022), which supersedes the 2011 edition.
  Cite the edition and year together; the number alone is ambiguous.
- **Annual revisions** — ICMJE recommendations are revised yearly (January 2026 at the time of
  writing). Cite the year or the citation is meaningless.
- **Retractions** — a paper's status can change after publication. Crossref hosts the Retraction Watch
  data, so "is this retracted" is a checkable question.
- **Language and browser features** — check Baseline before claiming availability; a feature in a
  spec is not a feature in the user's browser.

## Where this bends

Assumes the claim has a version. An undated observation of a live system cannot be rechecked, and it is the one most quoted later. `sift`

## Signals you got it wrong

- The claim says "currently" and nothing else.
- You cited a draft as if it were published.
- Your version number has no source and no date.
- Someone asks "as of when" and the answer is not in the document.
