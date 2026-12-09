---
id: cost-latency
component: cost-latency
domain: ai-engineering
summary: Know the input tokens before the call, cache the prefix that never changes, and stream so the first token lands early.
load_when: The bill is higher than expected or the feature feels slow — "why does one request cost 12 cents".
bends_when: the prompt prefix changes per request — caching then costs more than it saves
sources: [anthropic-docs, simonwillison]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**Input is controllable and output is cap-able.** The request is assembled before it is sent, and generation length is the one lever left once it is running. → Count the input first and set `max_tokens` from the task.

**Time to first token and total duration are different promises.** A streaming response feels fast even when the work takes seconds, so the two belong to separate budgets. → Stream for perceived latency and measure total cost separately.

**A cache that misses on every call is a surcharge.** Prefix caching charges for the write and only pays back on a hit. → Keep volatile values out of the prefix and measure the hit rate.

**A failed retry costs full price.** Each attempt is a fresh request, so an unreliable cheap model can cost more than a reliable expensive one. → Price the retry path when choosing a tier, not just the unit price.

## What good looks like

Cost per request is predictable from the request itself, and attributable to a feature. The stable prefix is cached, output is capped at what the task needs, and the user sees a first token in under a second regardless of total duration.

## How to

1. Count before sending: system prompt, history, retrieved context, expected output. Input is the part you control; output is the part you can cap.
2. Cache the stable prefix. Prefix caching needs an exact match from the first token, so the system prompt and static instructions go first and nothing interpolated goes into them.
3. Keep volatile values out of the prefix. A timestamp or a request id near the top invalidates the cache on every call — a one-line change that doubles the bill.
4. Stream. Time to first token is what users perceive; a 6-second total with 400ms to first token feels faster than 3 seconds of nothing.
5. Set `max_tokens` from the task, not from the model's maximum. An unbounded generation on a looping model is the classic five-figure invoice.
6. Batch anything non-interactive. A nightly classification run at half price beats the same work in a request path.
7. Tier by task: classification and extraction on the cheap model, synthesis and judgement on the expensive one. Log model id, input tokens, output tokens and cache hits per call.

## Worked example

```
[static system prompt + rubric]        ~1,800 tok  ← cached, 10% cost on hit
[retrieved context, per request]       ~1,200 tok  ← full price
[user message]                            ~80 tok
[max_tokens: 300]
```

Reordering those three blocks so the static part comes first is usually the largest single saving available.

## Variations

- **Retries cost full price** — a retry loop that fails half the time doubles the unit cost, which changes the model-selection maths.
- **Retrieved context is the dominant input cost** in RAG systems; trimming retrieved chunks is cheaper than switching models.
- **Structured output** is usually fewer tokens than prose for the same information, and cheaper to parse.
- **Streaming does not reduce cost** — it changes perceived latency only, so it belongs in the latency budget rather than the cost one.

## Where this bends

Assumes a stable prefix. Where the prefix changes per request nothing caches, and the prompt-caching advice costs more than it saves. `anthropic-docs`

## Signals you got it wrong

- Full conversation history resent on every turn, so cost grows quadratically within a session.
- `max_tokens` unset or set to the model maximum on every call.
- A timestamp in the system prompt, and a cache hit rate of zero.
- Cost known only from the monthly invoice, with no per-feature attribution.
- Latency measured end-to-end, so nobody knows whether the model or the retrieval is slow.
