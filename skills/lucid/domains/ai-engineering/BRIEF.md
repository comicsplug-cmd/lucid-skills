---
name: ai-engineering
scope: Context, prompts, tools, retrieval, evals, and agent limits.
description: |
  How-to guidance for assembling a context window and costing it, getting schema-conforming
  output, designing tool surfaces for a model, retrieval that is measured before it is
  trusted, evaluation that gates a change, and bounding what an agent is allowed to do. Use
  when integrating a model into a product, writing tools or an MCP server, debugging RAG, or
  changing a prompt or model in production.
---

# AI Engineering

Six guides. Search, then read the one that matches.

```sh
lucid search "tool description wrong tool" --domain ai-engineering
lucid retrieve ai-engineering/tool-design
```

The protocol layer is moving: MCP revision `2026-07-28` replaced the session model with stateless
self-contained requests and per-request capability negotiation, so older tutorials describing
`Mcp-Session-Id` and an `initialize` handshake describe a revision that no longer exists. Check the
revision before citing behaviour.

OWASP's LLM list is at the 2026 edition (August 2026); excessive agency moved up. Cite the year, because
the 2025 ordering is different.

Prompt and tool design are here. The service that hosts the model is `backend`; credentials and injection
as a class are `security`.
