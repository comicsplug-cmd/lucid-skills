---
id: model-selection
component: model-selection
domain: ai-engineering
summary: Choose the smallest model that clears a measured quality floor, and pin the version that cleared it.
load_when: Picking a model for a feature, or a provider ships a new one — "which model should we use for this".
bends_when: the eval set is smaller than the gap between two models — the measurement cannot separate them and the choice is noise
sources: [anthropic-docs, simonwillison, lilianweng]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A model choice without a quality floor is a preference.** The largest model wins every comparison until something defines what good enough means. → Write the four numbers down before comparing candidates.

**A public benchmark measures a different distribution.** Your inputs and failure costs are not the benchmark's, and the benchmark is contaminated by publication time. → Build the eval from real inputs with a pass condition.

**An eval smaller than the gap cannot separate the candidates.** A handful of cases turns a real difference into a coin flip dressed as evidence. → Size the set against the difference you need to detect and report the delta, not the winner.

**A floating alias changes the model under a fixed eval.** The alias moves while last month's score stays on the page. → Pin the dated version and re-run the eval on every change.

## What good looks like

Four numbers decided the choice: quality on your own eval, p95 latency, cost per thousand requests, and the context length the task actually needs. The model id is pinned to a dated version, so an alias change cannot silently move the quality floor.

## How to

1. Write the four numbers down before comparing anything. Without a quality floor, the largest model always wins and the decision is never revisited.
2. Build the eval first — 30 to 100 real inputs with a pass condition. A leaderboard measures a different distribution from yours, and public benchmarks are contaminated by the time they are published.
3. Test at the context length you will really use. Advertised maximum context is not effective recall; retrieval quality degrades well before the limit, and the degradation is task-specific.
4. Pin the dated version (`…-20250929`), not the floating alias. An alias update invalidates the eval you ran last month, and you find out from users.
5. Keep the model id in configuration, never in prompt text. Swapping tiers should be a config change with a redeploy, not a prompt rewrite.
6. Re-run the eval on every change and record the date and model id with the result. Otherwise a quality drop is indistinguishable from a prompt edit.
7. Price the fallback honestly. A cheap model that fails 8% of requests and retries on the expensive one often costs more than routing everything to the expensive one, and always has worse p95.

## Worked example

```
task: classify support ticket urgency
eval:    94% agreement on 120 labelled tickets   → floor 90%
p95:     1.2s at 400 output tokens
cost:    $0.9 / 1k requests
context: 2k in, 200 out                          → small tier clears it
```

A model twice as accurate at four times the cost is the wrong answer for a task already above its floor.

## Variations

- **Two-tier routing**: a classifier sends easy inputs to the cheap model and hard ones to the expensive model. Worth it only when the routing decision is itself cheap and reliable.
- **Fine-tuning or distillation** beats prompt engineering when the task is narrow, high-volume and the failure cost is low — and it needs the eval set to prove it.
- **Long context versus retrieval**: past roughly 100k tokens of input, retrieval is usually cheaper and more accurate than stuffing the window.
- **Open weights** trade per-token cost for operational cost: you now own latency, capacity and the upgrade decision.

## Where this bends

Assumes the eval can separate the candidates. When the eval set is smaller than the gap between two models, the choice is noise dressed as evidence. `anthropic-docs`

## Signals you got it wrong

- The model was chosen by reputation, and nobody can say what it was measured against.
- An unpinned alias in production, so a provider update changes behaviour with no deploy on your side.
- The eval was written after the choice, with the chosen model's outputs as the expected answers.
- Cost tracked only on the monthly invoice, so no one knows which feature spends it.
- Two models in production with no record of which one produced a given output.
