# Evaluation and Operations

## The evaluation set

Build it before the prompt. It is the only thing that turns prompt work from opinion into engineering.

| Property | Target |
|---|---|
| Size | 20–50 cases to start; 100+ once the feature matters |
| Source | Real inputs, not invented ones |
| Composition | ~60% typical, ~30% edge cases, ~10% adversarial |
| Labels | Expected output or a rubric, written by someone who knows the domain |
| Versioning | In source control, with the prompt version it was run against |

Include the cases that are awkward: empty input, a very long input, two languages mixed, a question the
system should refuse, a question whose answer is not in the corpus.

## Metrics

| Task | Metric |
|---|---|
| Extraction / classification | Exact match, field-level accuracy, confusion matrix |
| Retrieval | Recall@k (did the right document appear), MRR |
| Generation with a reference | Similarity plus human review; similarity alone misleads |
| Agent / tool use | Task success rate, tool-call correctness, iterations to success |
| Refusal | Correct-refusal rate and false-refusal rate — report both |

Report a confidence interval or the raw counts. "92% accurate" on 25 cases is 23/25, and the difference
matters.

## Model-as-judge

Useful for scale, biased in known ways:

- Prefers longer, more confident, more agreeable answers.
- Prefers its own family's style.
- Is inconsistent on borderline cases, and the inconsistency is not random.

Therefore: calibrate the judge against human labels on 30–50 cases and report agreement. If agreement
is below roughly 80%, the judge is not measuring what you think. Never use a judge to validate the same
model's output without a human reference set.

## Regression in CI

- Run the eval set on every prompt or model change. Block the merge on a drop beyond a stated threshold.
- Keep a **frozen baseline** of past outputs so drift is visible.
- Evals are slow and cost money: run the full set nightly, a 10-case smoke subset on every pull
  request.
- Record cost and latency alongside quality. A regression in latency is a regression.

## Token and cost budget

```
cost_per_request ≈ (input_tokens × input_price) + (output_tokens × output_price)
```

Levers, in order of effect:

1. **Shorter context.** Retrieved chunks are usually the bulk. Retrieve fewer, better.
2. **Caching.** Identical prefix and temperature 0 → cache. Many providers price cached input lower.
3. **Smaller model for the easy 80%.** Route by difficulty; escalate only on low confidence.
4. **Shorter outputs.** Ask for the format you need, not an essay.
5. **Batching** for non-interactive work.

State the budget per request and per month before launch. An unbounded feature with a per-token price is
a liability with a growth curve.

## Latency

- **Stream** anything user-facing over ~1s. Time to first token is what the user perceives.
- **Parallelise independent calls** rather than chaining them.
- **Rerank only the top N**, not the whole candidate set.
- **Show progress** for multi-step agents; a spinner with no text for 30s reads as broken.

## Fallback and degradation

Every model call has four failure modes, each with a defined behavior:

| Failure | Behavior |
|---|---|
| Timeout | Return a partial result if available; otherwise a clear "couldn't complete" with retry |
| Provider outage | Fall back to the secondary provider, or to the non-AI path |
| Refusal / low confidence | Say so, and offer the manual route |
| Invalid output (schema violation) | Retry once with the error appended; then degrade |

The non-AI path must exist. A feature that only works when a third party is up is a feature with a third
party's availability.

## Observability

Log per call: prompt version, model, input/output token counts, latency, finish reason, cost, and a
correlation id. **Not** the full prompt if it may contain PII.

Track: quality on the eval set over time, cost per request, p95 latency, refusal rate, and the rate of
schema-invalid outputs. Alert on the last two — they move first when something breaks.
