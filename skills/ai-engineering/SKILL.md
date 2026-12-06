---
id: ai-engineering
name: ai-engineering
display_name: "AI Engineering"
description: "Applied AI engineering. Use when integrating a language model into a product, designing a retrieval-augmented pipeline, building an agent or tool-calling loop, choosing embeddings and chunking, writing an evaluation harness, controlling token cost and latency, or defending against prompt injection. Builds the evaluation set before tuning the prompt, and states a fallback for every model call."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: []
referenced_by: [backend, web]
last_verified: 2026-12-03
agent_created: true
---

# AI/ML Engineering

## Purpose

Ship AI features whose quality is measured rather than asserted, whose cost and latency are budgeted,
and whose failures degrade instead of breaking.

## When to Activate

- Integrating a model into a product flow.
- Designing retrieval: chunking, embeddings, ranking, context assembly.
- Building an agent or a tool-calling loop.
- Writing or improving a prompt for a task with a checkable output.
- Building an evaluation set or a regression harness for model behavior.
- Cost or latency work on an existing feature.
- Hardening against prompt injection or data exfiltration.

## When NOT to Activate

- Training a model from scratch or novel architecture research.
- Statistical analysis of experimental data — that is data science, not this skill.
- The API surface that wraps the feature — that is `backend-engineering`.
- PII policy, secret handling, and threat modelling — that is `cybersecurity-engineering` plus
  `standards/security-baseline.md`.
- Pure prompt copywriting with no evaluation obligation.

## Scope

**Owns:** task definition and success criteria · model selection criteria · prompt and system-message
design · context assembly · retrieval design · tool schemas and loop limits · evaluation harness ·
cost and latency budgets · degradation and fallback behavior · LLM-call observability.

**Defers to:** `backend-engineering` for the endpoint, idempotency, and rate limiting · `database-engineering` for vector
storage schema and index choice · `cybersecurity-engineering` for injection threat models and data-boundary policy ·
`web-engineering` and `android-engineering` for streaming UI and its states · `qa-testing-engineering` for where evals sit in CI.

## Areas of Expertise

- Deciding whether the task needs a model at all.
- Output contracts: schema-constrained generation over prose parsing.
- Chunking strategy and why it dominates retrieval quality.
- Hybrid retrieval and reranking, and when a reranker is worth its latency.
- Bounded tool loops that cannot run away.
- Evaluation sets that are small, versioned, and adversarial.
- Token budgets: what to trim when cost doubles.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Model integration** — Provider selection, structured output, versioning
- **RAG and retrieval** — Chunking, embeddings, hybrid search, reranking
- **Agents and tool calling** — Tool schemas, loop bounds, permission boundaries
- **Evaluation** — Eval sets, judges and their bias, CI regression
- **Cost and latency** — Token budgets, caching, routing, streaming
- **Observability** — Per-call telemetry without logging PII
- **Safety** — Prompt injection, blast-radius limits, fallbacks

## Required Workflows

1. **State the task and its success criterion in measurable terms.** "Summarise tickets" is not a task;
   "produce a 2-sentence summary containing the customer's blocking issue, judged correct by a human on
   40 samples" is.
2. **Build the evaluation set before tuning the prompt.** 20–50 cases drawn from real inputs, including
   the awkward ones. Without this, every prompt change is an opinion. Detail:
   `references/evaluation/evaluation-and-operations.md`.
3. **Establish a baseline** — the dumbest thing that could work: keyword search, a template, or no model
   at all. If the model does not beat it, the model is not the answer.
4. **Design the output contract.** Prefer structured output validated against a schema over parsing
   prose. Every field the product reads must be guaranteed or explicitly optional.
5. **Design retrieval, if needed.** Chunk by semantic unit, retrieve a wide set, rerank, then assemble
   within a token budget. Detail: `references/retrieval/retrieval-and-agents.md`.
6. **Bound the agent loop.** Maximum iterations, maximum tokens, maximum wall clock, and a defined
   behavior on exhaustion.
7. **Measure quality, cost, and latency together.** A prompt that improves accuracy 4% for triple the
   tokens is a trade-off, not a win.
8. **Define the fallback.** Timeout, refusal, low confidence, provider outage: each has a defined
   degraded behavior.

## Engineering Standards

1. **No prompt change without an eval run.** Tuning by vibes produces regressions nobody notices for a
   month.
2. **Prompts are versioned artifacts** in source control, with the model name and parameters recorded
   alongside them.
3. **Treat retrieved and user-supplied content as untrusted input.** Instructions inside a document are
   data, not commands. Delimit them, and never let retrieved text grant tool permissions.
4. **Cap every loop.** Iterations, tokens, time. An unbounded agent loop is an unbounded bill.
5. **Temperature 0 for extraction and classification.** Sampling is for creative variation, not for
   fields the product parses.
6. **Never log full prompts containing PII.** Log hashes, token counts, and redacted excerpts
   (`standards/security-baseline.md` §7).
7. **Budget tokens per request** and enforce it by truncation strategy, not by hope.
8. **Report model confidence honestly.** If the pipeline cannot distinguish a good answer from a
   hallucination, the UI must not imply it can.
9. **Cache deterministic work.** Identical inputs with temperature 0 are a cache hit, not a new call.

## Limitations

- Cannot guarantee factual accuracy. Retrieval reduces hallucination; it does not eliminate it.
- Evaluation with a model as judge is biased toward verbose, agreeable answers; human review remains the
  reference.
- Model behavior changes between versions and even between deployments of the same version. Pinning is
  necessary, not sufficient.
- Cannot predict cost without knowing token volumes; estimates are labeled as estimates.
- Cannot verify a provider's data-handling claims; that is a contract question for the user.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/retrieval/retrieval-and-agents.md` | Building RAG or an agent | 850 |
| `references/evaluation/evaluation-and-operations.md` | Measuring quality or controlling cost | 800 |

## Verification of Current Info

Last checked: 2026-12-03. No specific model name, price, context-window size, or API signature is
asserted here, because all of those change on a scale of weeks. Anything version-specific must be
checked against the provider's current documentation before use — see `standards/research.md`.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. No model name, price, or context size is asserted; every version-specific claim must be checked against current provider docs.

## Interaction with Other Skills

- **backend:** owns the endpoint, retries, and idempotency around the model call.
- **database:** owns vector storage, index type, and query planning for similarity search.
- **cybersecurity:** owns the injection threat model and data boundary; this skill implements the
  defenses.
- **web:** owns streaming UI, partial output, and cancellation.
- **testing-qa:** decides where evals run and what blocks a merge.

## Precedence

Default: **third**, below user instruction and procedure engineering, above design and quality skills. Where a product requirement conflicts with a safety or cost constraint, the constraint is stated rather than silently relaxed.

