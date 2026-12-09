---
id: citation
component: citation
domain: technical-research
summary: Cite so the next reader can recheck the claim, not so the page looks sourced.
load_when: A claim from an external source is being written down — "where did this number come from".
bends_when: the claim is a number that will be revised — the citation has to carry the version and date, or the next reader checks a different fact
sources: [sift, icmje]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**A citation is instructions for rechecking, not a badge of having checked.** A link to a homepage leaves the reader to find the claim again. → Link the specific section, line, or artefact.

**A claim that changes needs its version and date inside the claim.** Without them the next reader checks a different fact and believes they confirmed yours. → Put the revision and the access date in the sentence itself.

**A copied citation inherits errors you did not see.** The confidence attached to it was earned by somebody else's reading. → Open the source before citing it.

## What good looks like

A reader can follow any claim to the thing that supports it in one step, see when it was checked, and
tell whether the source is primary. A citation that cannot be rechecked is decoration.

## How to

1. **Link the specific thing.** The anchor, the section, the line — not the site's homepage. A link
   that lands a reader in a search box is not a citation.
2. **Say what kind of source it is.** Primary (spec, source, dataset, filing), standard (a body's
   normative document), vendor (authoritative for their product), or secondary (reporting). The kind
   decides how much weight the claim can carry.
3. **Give the date.** Access date for anything that changes; publication date for anything that does
   not. Undated links rot into ambiguity.
4. **Quote the load-bearing sentence.** For a contested or surprising claim, the exact words let the
   next reader check your reading of it, not just your retrieval of it.
5. **Do not cite what you have not opened.** A citation copied from another document inherits that
   document's errors and adds a layer of confidence you did not earn.
6. **Prefer a stable identifier** — DOI, RFC number, commit SHA, standard number — over a URL that
   will be reorganised.

## Worked example

```
Weak:    "the docs say retries are capped at 3"
Strong:  "retries are capped at 3 by default; the limit is per-attempt
          budget, not per request — v4.2.0 release notes, section
          'Retry policy', commit 8f21c9a, checked 2026-12-06."
```

The strong version names the artefact, the version, the section, the commit, and the check date. It
can be falsified by one click, and a reader who disagrees can find the exact sentence.

## Variations

- **Code** — cite the commit SHA and file path, not "the repo". Branches move; SHAs do not.
- **Standards** — cite number, edition, and clause. "ISO 42010" is not a citation; "ISO/IEC/IEEE
  42010:2022, §4" is.
- **Datasets** — cite the version and the access date. A dataset without a version is a moving target.
- **Conversations** — an email or call is a source; name the role and the date, and mark it as
  personal communication rather than a document.

## Where this bends

Assumes the claim will not be revised. A figure that gets a later correction needs its version and date in the
citation, or the next reader checks a different fact than the one you cited. `icmje`

## Signals you got it wrong

- A link that 404s, or resolves to a homepage.
- Two claims citing the same source for different things it does not say.
- Citations with no dates on time-sensitive claims.
- You cannot say, without looking, what the source's first sentence is.
