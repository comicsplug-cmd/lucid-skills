---
id: synthesis
component: synthesis
domain: technical-research
summary: Separate agreement, disagreement and silence, and keep the citation next to the claim it supports.
load_when: Combining several sources into one answer — "the sources contradict each other and I have to write something".
bends_when: the sources describe different populations — the agreement is verbal, and pooling them averages two different questions
sources: [cochrane-handbook, sift]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**Silence is a finding.** A question none of the sources addresses differs from one they all answer the same way. → Report the gap explicitly.

**A disagreement resolved by averaging is a fabrication with a number attached.** "Around 15s" hides the reason the sources differ. → Name the disagreement and keep the citation beside each claim.

**Agreement across different populations is verbal, not evidential.** Pooling them answers a question neither study asked. → Keep the populations separate and say whose answer it is.

## What good looks like

The answer states what the sources agree on, where they disagree and why, and what none of them addresses. Every claim sits next to the source that supports it, and inference is marked as inference.

## How to

1. Sort claims into three piles: agreement, disagreement, silence. Silence is a finding — nobody addressing a question is different from everybody agreeing on it.
2. Weight by evidence type: a specification outranks a blog post, a measured result outranks an opinion, a primary source outranks a summary of it.
3. Name the disagreement instead of averaging it. "A says 5s, B says 30s, and B measured on larger data" is an answer; "around 15s" is a fabrication with a number attached.
4. Keep the citation beside the claim. A reader checking one sentence should not have to read four paragraphs to find out where it came from.
5. Separate what the sources say from what you concluded, and mark the conclusion. Blending the two is how a synthesis becomes an unsourced opinion.
6. State confidence with its reason: "likely — two independent sources and a specification agree".
7. Report the gaps explicitly. The question the sources did not answer is often the most useful sentence in the document.

## Worked example

```
Sources agree     retries must be idempotent (spec §9.2, two vendors)
Sources disagree  default backoff: 1s vs 5s — differs by workload
Silent            behaviour under concurrent retries
Confidence        medium on the default, low on concurrency
```

## Variations

- **Systematic reviews** require a protocol, an inclusion rule and a heterogeneity measure before synthesis; the discipline is the point.
- **Competitive synthesis** weighs vendor claims against observed behaviour, and treats marketing pages as claims rather than evidence.
- **Incident synthesis** weighs logs and timelines over recollection, and states where the timeline is inferred.
- **Narrative synthesis** suits a small, heterogeneous set; it still needs the three piles.

## Where this bends

Assumes the sources study the same population. Where they do not, the agreement is verbal and pooling them
averages two different questions into one answer that answers neither. `cochrane-handbook`

## Signals you got it wrong

- Every source summarised in turn, with no claim about what is true.
- A contradiction resolved by picking the source you read first.
- Citations collected at the end of the paragraph, covering four claims.
- A confident answer to a question no source addressed.
- Numbers averaged across studies with different methods.
