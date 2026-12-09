---
id: source-triage
component: source-triage
domain: technical-research
summary: Judge the source before you read it, laterally, in under a minute.
load_when: A page, post, or paper is about to be treated as evidence — "is this blog post trustworthy".
bends_when: the source is the only one available — lateral reading finds nothing, and the claim has to be marked as single-sourced rather than trusted
sources: [sift]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**Reading a source tells you how it argues, not whether to trust it.** Provenance and interest live outside the page, so attention spent inside it cannot find them. → Read about the source before reading the source.

**Agreement across independent origins is the signal.** Two pages repeating one press release are one source counted twice. → Trace the claim to its origin and count origins rather than pages.

**When only one source exists, lateral reading has nothing to find.** The honest result is single-sourced, not checked. → Mark it as such rather than presenting it as corroborated.

## What good looks like

You know what a source is — who wrote it, what they gain from it, whether anyone independent
agrees — before you spend attention on its contents. The judgement takes under a minute and
happens outside the page, not inside it.

## How to

SIFT, four moves:

1. **Stop.** Before reading, ask whether you know the site and its reputation. If not, the next
   three moves are how you find out. Also stop when fact-checking starts to sprawl: restate the
   question you actually need answered.
2. **Investigate the source.** Leave the page and search for the author or organisation. The
   question is not "is this reputable" in the abstract but "what expertise and what interest does
   this source have in this claim".
3. **Find better coverage.** If you care about the claim rather than this telling of it, ignore the
   page and look for the best available treatment, plus what the consensus is. Agreement across
   independent sources is the signal; a single confident page is not.
4. **Trace to the original.** A quote, statistic, or finding has usually been re-reported. Follow it
   back to the paper, the dataset, the filing, the transcript. Most distortions happen in the
   retelling, not the original.

The move that does the work is **lateral**: open a new tab and read *about* the source rather than
deeper *into* it. Reading down a page tells you how it argues; reading across tells you whether to
bother.

## Worked example

A blog post says a framework "dropped support for Node 18 last month".

- Lateral: search the project's releases page and changelog. The release note says Node 18 is
  deprecated with removal scheduled — not dropped.
- Original: the linked GitHub issue is a proposal, still open.
- Verdict: the direction is right, the tense is wrong, and the citation is to an intention rather
  than a fact. Report it as scheduled, with the issue as the source.

## Variations

- **Code and docs** — the source is the repository. Check the last commit date on the file, not the
  README badge. A file untouched for three years describes the version it shipped with.
- **Benchmarks** — investigate who paid for the hardware and who wrote the harness before comparing
  numbers. Cross-vendor benchmarks rarely measure the same thing.
- **Vendor documentation** — authoritative for what the product does, interested in what it is good
  for. Use it for behaviour, not for comparison.
- **Preprints** — a preprint is a claim awaiting review. Cite it as a preprint and say so.

## Where this bends

Assumes a second source exists. Where only one does, lateral reading finds nothing, and the claim has to be
marked single-sourced rather than presented as checked. `sift`

## Signals you got it wrong

- The citation resolves to a blog post that cites another blog post.
- You can state the claim but not who is asserting it.
- The source is a summary and you have not seen the thing it summarises.
- You found one source and stopped, because it agreed with you.
