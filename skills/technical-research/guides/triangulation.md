---
id: triangulation
component: triangulation
domain: technical-research
summary: When two sources disagree, the disagreement is the finding — do not average it away.
load_when: Two credible sources conflict, or a claim's status is disputed — "two sources say different things".
bends_when: the disagreement is in the measurement, not the conclusion — the instruments differ and averaging them hides which one is wrong
sources: [sift, icmje]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**A conflict is usually about the question, not the answer.** Two numbers often measure different payloads, definitions, or populations. → Check that both sources are about the same thing before weighing them.

**The primary artefact outranks commentary about it.** A secondary summary inherits its author's errors and adds a layer of confidence that was never earned. → Prefer the spec, code, or dataset and keep the secondary as a footnote.

**When instruments differ, averaging destroys the disagreement.** The two numbers are readings of different things, and their mean answers neither question. → Name which instrument is wrong before combining them.

## What good looks like

The conflict is resolved into one of four outcomes, stated plainly: they measure different things,
one is out of date, one is wrong, or the question is genuinely unsettled. "Sources differ" alone is
not an outcome.

## How to

1. **Check that they are about the same thing.** Most conflicts are definitional. Two throughput
   numbers, two different payloads; two "supported versions", one meaning tested and one meaning
   best-effort.
2. **Check the dates.** A conflict between 2022 and 2026 is usually not a conflict. The older one is
   history.
3. **Check independence.** Two sources repeating one origin is one source. Ask whether both trace
   back to the same press release, vendor, or paper.
4. **Prefer the primary artefact.** Spec, RFC, changelog, source code, database — over commentary
   about them. If a secondary source and the primary disagree, the primary wins and the secondary is
   worth a footnote.
5. **Weight by method, not confidence.** A benchmark with a published harness beats a claim with an
   adjective. Confidence in tone carries no information.
6. **Name the residue.** If after all this the disagreement stands, that is the answer: state both
   positions, who holds them, and what evidence would settle it.

## Worked example

Two sources disagree on whether a library supports a feature.

```
A: docs site says "supported"
B: an open issue says "not implemented"
```

- Same thing? The docs describe the API surface; the issue is about a backend that raises
  `NotImplementedError`.
- Dates? Docs updated last week, issue open for two years.
- Primary? The code. `grep -r NotImplementedError src/` settles it in ten seconds.

Outcome: the API exists, the backend does not implement it. Report that, not "sources differ".

## Variations

- **Standards** — a spec and its implementations legitimately diverge. The spec is normative; the
  divergence is a bug in the implementation, and worth naming as one.
- **Performance claims** — nearly always different workloads. Compare the harness before the number.
- **Security advisories** — the vendor advisory and the CVE record can disagree on affected ranges.
  The vendor's is authoritative for their product; the CVE record is authoritative for the
  identifier.
- **Medical and health claims** — ICMJE recommendations govern reporting, so a claim without the
  reported method is unassessable rather than merely uncertain.

## Where this bends

Assumes the disagreement is about the conclusion. Where the instruments differ, the disagreement is in the
measurement, and averaging the two hides which one is wrong. `sift`

## Signals you got it wrong

- You wrote "it depends" without saying what it depends on.
- You picked the source that was easier to cite.
- You averaged two numbers that measured different things.
- Your two sources share an author, a funder, or a press release.
