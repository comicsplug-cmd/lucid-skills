---
name: ai-engineering
lucid: domain
description: |
  Builds and hardens LLM-powered features: agent orchestration, tool design, retrieval, context budgeting, memory, structured output, evaluation, guardrails, tracing, cost and latency, model selection. Use when the work involves a model call, an agent loop, a prompt pipeline, RAG, evals, or token spend. Not for: training or fine-tuning maths, general backend services, or how the output is presented.
agent_created: true
---

# AI Engineering

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (13)

| Component | Principles | Knowledge |
|---|---|---|
| [Agent Safety](Agent Safety/Agent Safety.md) | 4 | 3 |
| [Agent Tracing](Agent Tracing/Agent Tracing.md) | 4 | 2 |
| [Client AI](Client AI/Client AI.md) | 4 | 3 |
| [Context Budget](Context Budget/Context Budget.md) | 4 | 3 |
| [Cost Latency](Cost Latency/Cost Latency.md) | 4 | 2 |
| [Evaluation](Evaluation/Evaluation.md) | 4 | 4 |
| [Guardrails](Guardrails/Guardrails.md) | 4 | 3 |
| [Memory](Memory/Memory.md) | 4 | 3 |
| [Model Selection](Model Selection/Model Selection.md) | 4 | 3 |
| [Orchestration](Orchestration/Orchestration.md) | 4 | 3 |
| [Retrieval](Retrieval/Retrieval.md) | 4 | 2 |
| [Structured Output](Structured Output/Structured Output.md) | 4 | 4 |
| [Tool Design](Tool Design/Tool Design.md) | 4 | 3 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs how the principles below are used: consult it at judgement points above the floors each component names.

Keep routing active: if the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router; there is no router skill.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a situation where the standard fails, and it names the
practitioner note that resolves it.
