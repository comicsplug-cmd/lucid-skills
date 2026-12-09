---
id: verify
component: verify
domain: current-affairs
summary: Verify against the primary artefact, with a date and a confidence you can defend.
load_when: A specific claim needs rechecking against its source — "is this claim still true".
bends_when: the primary artefact is gone — the claim survives only in a secondary summary and the confidence has to drop
sources: [crossref, icmje, retraction-watch]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A claim must be quoted before it is checked.** A vague "the guide says X is current" can be neither confirmed nor refuted. → Write the precise sentence, with its version and date, first.

**A search result is a lead, not a citation.** The source named in the guide is the thing that can confirm or refute it. → Open that source and record the final address and access date.

**When the primary artefact is gone, the receipt breaks but the sentence need not.** The claim survives in a summary with less support, and confidence has to reflect that. → Mark it unreachable, name an archived copy with its capture date, and lower the confidence.

## What good looks like

The exact claim is quoted, the source it depends on is opened, and the verdict is one of confirmed,
changed, unverifiable, or retracted — with the access date attached.

## How to

1. **Quote the claim before looking.** Write down the precise sentence, including its version and date.
   A vague "the guide says X is current" cannot be confirmed or refuted.
2. **Open the source named in the guide.** If it has moved, follow redirects and record the final URL. A
   dead link is a finding even when another page says the same thing.
3. **Prefer the primary artefact.** Specification, registry, changelog, release notes. A search result
   is a lead, not a citation.
4. **Record the access date.** A claim without one silently becomes permanent. ICMJE's recommendations
   are dated January 2026; that date is the only thing making the citation honest in five years.
5. **Check status as well as content.** For a paper, check retractions and corrections in Crossref's
   open data. A retracted source is not weak evidence; it is no longer evidence.
6. **Allow the fourth verdict.** "Unverifiable" is legitimate when the source is gone or never stated the
   claim. Reporting "confirmed" because you found a similar claim is the failure.
7. **Watch for integrity signals, not just retractions.** Retraction Watch also tracks corrections,
   hijacked journals and duplicated images. A paper can be questionable before it is retracted, so the
   check is broader than one flag.

## Worked example

```
Claim    "ICMJE recommendations are revised annually; current
          version January 2026."
Source   icmje.org/recommendations (opened 2026-12-07)
Found    page header reads "Updated January 2026".
Verdict  confirmed; access date 2026-12-07.

Claim    "the full retraction dataset is at labs.crossref.org/api"
Source   Crossref blog, edited 2024-10-10.
Found    edit redirects to gitlab.com/crossref/retraction-watch-data
Verdict  changed; propose new URL, keep the old as history.
```

The second case is the common one: the source is still authoritative and the location moved.

## Variations

- **Standards** — check the edition number and clause, not just the page. Numbering moves between editions.
- **Specifications** — check the revision date on the spec itself, not an announcement about it.
- **Prices and availability** — check the exact region and currency. A price from a different market is
  not the same claim.
- **Internal documentation** — check the file's last commit, and whether the code still matches. Docs can
  be current and wrong at the same time.

## Where this bends

Assumes the primary artefact exists. Where it is gone the claim survives only in a secondary summary, and the confidence has to drop. `icmje`

## Signals you got it wrong

- The verification cites a search result.
- "Confirmed" with no access date.
- A dead URL was replaced by a similar page from a different publisher.
- A retracted source is still quoted as evidence.
