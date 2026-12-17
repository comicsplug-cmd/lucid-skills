---
type: knowledge
kind: practitioner
url: https://www.anthropic.com/engineering/building-effective-agents
---

# Anthropic: Building Effective Agents

Workflows vs agents, routing, parallelization, checkpoints and stopping conditions.

<https://www.anthropic.com/engineering/building-effective-agents>

## Locator

> Workflows are systems where LLMs and tools are orchestrated through predefined code paths.
> — Building Effective Agents, Anthropic

> Agents, on the other hand, are systems where LLMs dynamically direct their own processes and tool usage, maintaining control over how they accomplish tasks.
> — Building Effective Agents, Anthropic

> LLMs can sometimes work simultaneously on a task and have their outputs aggregated programmatically.
> — Workflow: Parallelization, Building Effective Agents

> The task often terminates upon completion, but it’s also common to include stopping conditions (such as a maximum number of iterations) to maintain control.
> — Building Effective Agents, Anthropic

> Agents can then pause for human feedback at checkpoints or when encountering blockers.
> — Building Effective Agents, Anthropic

> Routing classifies an input and directs it to a specialized followup task.
> — Workflow: Routing, Building Effective Agents

Cited by [Orchestration](../../Orchestration.md).
