---
id: uncertainty
component: uncertainty
domain: technical-research
summary: UNKNOWN is a finding, and a calibrated one is worth more than a confident guess.
load_when: The evidence does not settle the question, or the answer is a probability — "I'm not sure this is right".
bends_when: the decision cannot wait for the gap to close — the honest output is a range with its cost of being wrong, not UNKNOWN
sources: [sift, cope-retraction]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**UNKNOWN is a state of the evidence, not of the decision.** Reporting it answers the research question while leaving the operational one open. → Say what would close the gap and what happens meanwhile.

**Four states collapse into one confident register under pressure.** Verified, inferred, assumed, and unknown look identical in prose unless they are named. → Label each claim with the state it is in.

**When the decision cannot wait, the useful output is a range with costs.** A bare UNKNOWN gives the decision-maker nothing to act on; the cost of being wrong at each end does. → Give the range and its failure direction.

## What good looks like

The answer states what is known, what is not, and what would settle it — in that order. A reader can
tell the difference between "I checked and it is not knowable from here" and "I did not check".

## How to

1. **Separate the four states.** Verified (a primary source says it), inferred (follows from verified
   facts), assumed (a working default, named as one), unknown (no source). Collapsing these into one
   confident register is the failure.
2. **Say what would settle it.** "No public source states the limit; the vendor's support matrix
   would" tells the reader how to close the gap. "Unclear" does not.
3. **Quantify only what you can.** "Two of three independent sources agree" is honest. "80% confident"
   invented from nothing is worse than no number, because it looks measured.
4. **Name the failure direction.** If you are wrong, what breaks? A wrong version number in a comment
   and a wrong isolation level in a payment path are not the same risk, and the second deserves a
   flag rather than a hedge.
5. **Do not launder absence into evidence.** "I could not find X" is not "X does not exist". Say which
   one you mean.
6. **Mark the boundary of the check.** What did you actually look at? A claim verified against one
   vendor's docs is verified for that vendor only.

## Worked example

Question: does this library support streaming responses on the runtime in use?

```
Verified:   the API has a streaming method (source, v4.2.0, checked).
Unknown:    whether the runtime's fetch implementation supports
            ReadableStream — no statement in the docs either way.
Inferred:   the runtime is Node 18+, which does, so it probably works.
Risk:       low — a failure is a thrown error at call time, not silent
            corruption.
Next:       one 10-line test settles it in under a minute.
```

That is more useful than "yes, it supports streaming", and it took the same effort.

## Variations

- **Retracted work** — treat a retracted source as unknown, not as weak evidence. Crossref hosts the
  Retraction Watch data, so the check is cheap.
- **Estimates in planning** — give a range and the assumption that moves it, not a single number.
- **Security** — an unpatched unknown is a risk statement, not an uncertainty to be softened.
- **Absence of evidence** — a missing changelog entry does not mean nothing changed; it means the
  changelog is not a source for that question.

## Where this bends

Assumes the decision can wait for the gap to close. Where it cannot, the useful output is a range with the cost
of being wrong at each end, not UNKNOWN. `sift`

## Signals you got it wrong

- A confident claim with no citation and no hedge.
- A hedge on everything, which carries as little information as confidence on everything.
- "It should work" with no statement of what happens if it does not.
- You reported a search failure as a negative finding.
