---
id: agent-tracing
component: tracing
domain: ai-engineering
summary: Record every step with its prompt, tools, tokens and output, so a bad answer can be replayed rather than guessed at.
load_when: Debugging a model feature that misbehaved — "it gave a wrong answer yesterday and we have no idea why".
bends_when: the trace store becomes a second copy of every prompt, so redaction is a retention obligation and not a nicety
sources: [anthropic-eng, eugeneyan]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A wrong answer cannot be reproduced from the answer alone.** The output was determined by a prompt, a tool result and a model version that are gone after the call. → Record the inputs with the output so a regression can be replayed.

**The store inherits every promise the prompt made.** A trace is a second copy of what the user said, held under different retention rules. → Redact at write time rather than at read time.

**Cost and latency belong to the step, not the request.** A single total cannot tell which of six calls spent the money. → Attribute every span before aggregating.

**Uniform sampling is blind to the complaint.** A one percent sample of successes and failures is enough for a distribution and useless for the one customer who called. → Keep every failure at full fidelity and sample the successes.

## What good looks like

Each request produces one trace with a span per model call and per tool call, carrying the model id, token counts, latency and the inputs. A wrong answer can be replayed from the trace without asking the user to reproduce it.

## How to

1. One trace per user request, one span per step. The span is where the debugging happens: model call, tool call, retrieval, guardrail.
2. Record the inputs that determined the output — system prompt hash, retrieved chunk ids, tool arguments — and the output itself. A trace without the prompt cannot explain a regression.
3. Record cost and latency per span, not per request. A trace tells you which of the six calls spent the money.
4. Redact on write: PII out of prompts, secrets out of tool arguments. A trace store is a second copy of everything the model saw, and it inherits every retention obligation.
5. Sample aggressively for success and keep every failure. Full-fidelity traces are expensive; the ones you need are the ones that went wrong.
6. Link the trace id to the eval case when a failure becomes a test, so the regression has its evidence attached.
7. Keep traces queryable by model version. After a model change, the first question is always "which traces ran on the old one".

## Worked example

```
trace req_7f3a  (1.8s, 2,410 tok, $0.004)
├─ retrieve    38ms   12 chunks → 5
├─ model      1.2s    claude-sonnet-4-5  in 2,100 / out 210
├─ tool:get_order  90ms  {id: "ord_19"}  → 200
└─ guardrail   12ms   pass
```

The middle span is the one that explains both the latency and the answer.

## Variations

- **OpenTelemetry** carries model spans alongside service spans, which is how a slow agent is attributed to the model or to the database.
- **Replay** needs determinism: record the tool responses, or a replay hits production again with different data.
- **Conversation traces** span multiple requests; the trace id has to survive the session, not just the call.
- **Production sampling** at 1% is enough for latency distributions and useless for a specific complaint.

## Where this bends

Assumes the trace is metadata. It is a second copy of every prompt, so redaction is a retention obligation — the store inherits every data-handling promise the prompt made. `anthropic-eng`

## Signals you got it wrong

- Logs with the final answer and no prompt.
- A wrong answer reproducible only by asking the user what they typed.
- Cost known per month, not per trace.
- Traces containing raw customer data with no retention policy.
- No way to tell which model version produced an output.
