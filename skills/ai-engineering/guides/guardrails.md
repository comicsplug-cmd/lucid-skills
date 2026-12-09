---
id: guardrails
component: guardrails
domain: ai-engineering
summary: Decide the categories that matter, filter the output as well as the input, and write refusals that leave a next step.
load_when: Shipping a model feature to users who can type anything — "someone got it to say something we can't publish".
bends_when: the legitimate query is rare and looks like the harmful one — a filter tuned for recall blocks the medical question too
sources: [owasp-llm, nist-ai-rmf, eugeneyan]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A category without an action is not a policy.** "We don't allow that" does not tell the pipeline whether to block, redact, escalate or allow with a caveat. → Map each category to one named action before writing a rule.

**Harm can arrive through a harmless-looking question.** The input is fine; the injection is in the retrieved text and the failure appears in the output. → Filter the output as well as the input.

**A filter tuned for recall spends its budget on lookalikes.** Rare legitimate questions sit near the harmful ones in the same space, so a broad net catches them too. → Measure the false-positive rate on benign prompts and treat over-refusal as a defect.

**A refusal that offers no next step ends the session.** The user's underlying task is still there after the blocked request. → Name the adjacent thing the system can do in the refusal.

## What good looks like

Each category the product must not produce has a named action — block, redact, escalate, allow with a caveat — and the action fires on output as well as input. A refusal names what the system can do, so the conversation continues instead of stopping.

## How to

1. Enumerate the categories for this product, not in general: self-harm, weapons, sexual content involving minors, illegal instruction, medical or legal advice, competitor defamation. Each maps to one action.
2. Filter output, not only input. Injection arrives as a legitimate question and produces the bad answer later; the input looks fine.
3. Redact PII before the call and before the response leaves — regex for structured identifiers, a named-entity pass for names and addresses. Log the redaction, never the value.
4. Add a moderation classifier as a second opinion where the platform offers one. It catches tone and intent that keyword rules miss, and the two disagreeing is itself a signal.
5. Write refusals that name the adjacent thing you can do: "I can explain how the mechanism works, but not a dose for you". A bare refusal ends the session.
6. Log every trigger with category, input hash and outcome. A guardrail without telemetry is either blocking too much or blocking nothing, and you cannot tell which.
7. Test with a versioned adversarial set — jailbreak framings, encodings, translations, roleplay. One hand-written probe proves the filter runs, not that it holds.

## Worked example

```
input ──▶ PII redaction ──▶ model ──▶ output classifier ──▶ policy action
                                        │
                                        ├─ allow
                                        ├─ allow + caveat
                                        ├─ rewrite (redact the span)
                                        └─ refuse (with the adjacent offer)
```

Redaction sits on both sides because the model can reconstruct an identifier it was given.

## Variations

- **Streaming complicates output filtering** — the user sees tokens before the classifier finishes. Buffer until a sentence boundary, or classify per chunk and retract on trigger.
- **On-device filtering** keeps text local but caps you at a small classifier; it is the right trade for private content.
- **Jurisdiction changes the list**, not the mechanism — the same pipeline with a different category table per market.
- **Over-refusal is a defect too**: measure the false-positive rate on benign prompts, or the feature quietly stops working for legitimate users.

## Where this bends

Assumes the harmful query is distinguishable. Where the legitimate query is rare and shaped like the harmful one, a filter tuned for recall blocks the medical question too. `owasp-llm`

## Signals you got it wrong

- Regex on the input only, with the output streamed straight to the DOM.
- A refusal that returns `200` with empty content, so the client shows a blank panel.
- PII visible in request logs because redaction ran after logging.
- A guardrail tuned until nothing triggers, and nobody noticed the feature stopped answering.
- The adversarial set lives in a notebook that has not been run since the model changed.
