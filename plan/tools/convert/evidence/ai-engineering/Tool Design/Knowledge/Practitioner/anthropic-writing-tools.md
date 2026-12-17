---
type: knowledge
kind: practitioner
url: https://www.anthropic.com/engineering/writing-tools-for-agents
---

# Anthropic: Writing Effective Tools for Agents

Choose, namespace, consolidate and optimize tools; return high-signal context and clear errors.

<https://www.anthropic.com/engineering/writing-tools-for-agents>

## Locator

> More tools don’t always lead to better outcomes.
> — Writing effective tools for agents, Anthropic

> A common error we’ve observed is tools that merely wrap existing software functionality or API endpoints—whether or not the tools are appropriate for agents.
> — Writing effective tools for agents, Anthropic

> When tools overlap in function or have a vague purpose, agents can get confused about which ones to use.
> — Writing effective tools for agents, Anthropic

> Namespacing (grouping related tools under common prefixes) can help delineate boundaries between lots of tools; MCP clients sometimes do this by default.
> — Writing effective tools for agents, Anthropic

> tool implementations should take care to return only high signal information back to agents.
> — Writing effective tools for agents, Anthropic

> lots of tool errors for invalid parameters might suggest tools could use clearer descriptions or better examples.
> — Writing effective tools for agents, Anthropic

> Tracking tool calls can help reveal common workflows that agents pursue and offer some opportunities for tools to consolidate.
> — Writing effective tools for agents, Anthropic

Cited by [Tool Design](../../Tool Design.md).
