---
id: orchestration
component: orchestration
domain: ai-engineering
summary: Give every handoff a schema and every loop a deadline, and prefer one agent until it provably fails.
load_when: Splitting a task across several model calls or agents — "the agent loops forever" or "the second agent ignores what the first found".
bends_when: the sub-tasks are not independent — parallel agents duplicate work or contradict each other, and the merge is the real problem
sources: [lilianweng, mcp-spec, anthropic-tools]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**Two steps that need the same context are one step.** Splitting them duplicates the input and each half loses what the other knew. → Decompose at information boundaries, not at nouns.

**A free-text handoff drops its contract exactly when it matters.** The receiving step cannot tell a partial result from a completed one. → Give each handoff a schema and validate before the next step reads it.

**The model stopping talking is not a termination condition.** A loop needs a condition defined outside the model's own output. → Make termination explicit with a done tool or a checker, and bound steps, tokens and wall clock.

**Parallel work creates a merge problem.** Agents working on overlapping sub-questions produce duplicates and contradictions that the fan-out did not solve. → Keep the merge explicit and start with one agent until a named failure justifies the graph.

## What good looks like

Each step has one job and an output contract the next step validates. The loop terminates because a condition was met or a budget ran out, not because the model stopped emitting tokens. A failed handoff surfaces as an error rather than a plausible-looking empty result.

## How to

1. Decompose by information boundary. Two agents that need the same context are one agent; splitting them duplicates the context and loses what the other knew.
2. Give each handoff a JSON Schema and validate before the next step reads it. Free-text handoffs drop the constraint exactly when it matters.
3. Bound the run on three axes: steps, tokens and wall clock. A step cap alone still permits one enormous step.
4. Make termination explicit — a `done` tool the model must call, or a checker that decides. "The model stopped talking" is not a termination condition.
5. Pass a summary forward, not the transcript. History that grows with each hop makes cost quadratic and pushes the original instruction out of attention.
6. Log every step with input, output, cost and duration. A multi-agent failure cannot be diagnosed from the final answer.
7. Start with one agent and tools. Most decompositions add latency and a new class of failure without adding capability; adopt the graph when a single agent has a measured, named failure.

## Worked example

```json
{
  "name": "submit_findings",
  "input_schema": {
    "type": "object",
    "required": ["claims", "unresolved"],
    "properties": {
      "claims":     { "type": "array", "items": { "$ref": "#/$defs/claim" } },
      "unresolved": { "type": "array", "items": { "type": "string" } }
    }
  }
}
```

`unresolved` is the field that makes the handoff honest: an agent that found nothing says so instead of inventing a claim.

## Variations

- **Supervisor pattern** — one agent routes and the others never talk to each other. Easiest to trace, and the supervisor's context becomes the bottleneck.
- **Parallel fan-out** with a merge step suits independent sub-questions; the merge is where duplicates and contradictions have to be resolved explicitly.
- **Deterministic workflow with model steps inside** beats an agentic loop whenever the sequence is known — code for control flow, models for judgement.
- **Peer handoff** (A passes to B, B can pass back) needs a hop counter, or the two agents bounce a task between them indefinitely.

## Where this bends

Assumes the sub-tasks are independent. Where they overlap, parallel agents duplicate work or contradict each other and the merge is the actual problem. `lilianweng`

## Signals you got it wrong

- Agent A's output parsed with a regex because the schema was "too much work".
- A `while True` loop whose only exit is the model choosing to stop.
- Retries with no cap, so a stuck agent bills for an hour.
- The same 40k-token context attached to all five agents in the graph.
- A wrong answer with no record of which agent produced it.
