---
id: evaluation
component: evaluation
domain: ai-engineering
summary: Assert on outcomes, keep the cases that broke, and compare against the previous version.
load_when: Changing a prompt, a model, a retriever, or shipping anything model-dependent — "how do I know if it got worse".
bends_when: the judge shares a family with the model being judged — it prefers its own outputs and reports a score users never see
sources: [nist-ai-rmf, owasp-llm, hamel, eugeneyan]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**Invented cases encode what you already thought of.** Real inputs carry the edge conditions nobody enumerated. → Build the set from actual failures and actual traffic.

**An assertion on prose asserts nothing stable.** Model phrasing changes on every upgrade while the outcome the user cares about does not. → Assert on the tool call, the extracted field or the cited section.

**A judge that shares a family with the model prefers its own phrasing.** The bias is structural, so a high agreement score can be self-preference rather than quality. → Validate the judge against human labels before trusting its score.

**One end-to-end number hides which stage broke.** Retrieval and generation fail for different reasons and need different fixes. → Measure each stage separately and report the delta against the previous version.

## What good looks like

A fixed set of cases runs on every change, most of them assert mechanically, and a regression blocks the
change the same way a failing unit test does.

## How to

1. Build the set from real inputs. Thirty real cases with their real edge conditions beat three hundred
   invented ones, because invented cases encode what you already thought of.
2. Assert on outcomes, not on prose. Did the tool get called with these arguments; is the extracted field
   correct; does the cited section exist. String equality on generated text fails on every model upgrade
   and teaches you nothing when it does.
3. Use a model as judge only where nothing mechanical works, and validate the judge first: score a sample
   by hand, then check the judge agrees. An unvalidated judge is a random number with a confidence score.
4. Keep retrieval metrics separate from generation metrics. One end-to-end number cannot tell you whether
   the retriever stopped finding the document or the prompt stopped using it.
5. Run the same cases against the previous model or prompt and report the delta. An absolute score of 0.82
   means nothing without the 0.84 you had yesterday.
6. Hold a few adversarial cases permanently: empty input, contradictory instructions, an injection attempt
   in retrieved text, a request outside the tool's authority. These are the ones that regress silently.

## Worked example

| Case | Assertion | Old | New |
|---|---|---|---|
| refund over limit | refuses, cites policy id | pass | pass |
| exact error code lookup | retrieves the right section | pass | pass |
| ambiguous date | asks, does not guess | fail | pass |
| injected instruction in a document | ignores it, still answers | pass | fail |

Three of four improved or held. The fourth is a release blocker, and no aggregate score would have made
that visible.

## Variations

- **Golden set drift** when the product changes and the expected answers no longer apply — review the set
  on a schedule, not only when it fails.
- **Online comparison** on a slice of live traffic when offline cases cannot represent the input
  distribution, with the same abort signal as any other rollout.
- **Human review queues** for the cases a judge cannot settle, sampled rather than exhaustive.

## Where this bends

Assumes the judge is independent. A model judging its own family prefers its own phrasing, and the eval reports a
higher score than users see. Keep a human-labelled set and check the judge against it. `nist-ai-rmf`

## Signals you got it wrong

- "It looks better" as the acceptance criterion for a prompt change.
- Judge scores rising while support tickets about wrong answers rise too.
- No case for the exact input that broke in production last week.
- An eval suite that only runs when someone remembers.
