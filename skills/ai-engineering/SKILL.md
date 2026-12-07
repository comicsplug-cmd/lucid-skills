---
name: ai-engineering
description: |
  Search tool for AI Engineering practice. MANDATORY: run FIRST for any AI Engineering task, before writing
  code or answering from memory. Trigger immediately for: LLM, prompt, context window, token budget, tool call, function calling, MCP, structured output, JSON schema, RAG, embedding, retrieval, eval, judge, agent, injection. Do not trigger for:
  general backend APIs, model training, GPU operations.
---

# AI Engineering

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "tool description model calls wrong tool" --domain ai-engineering
```

`components.tsv` lists what this domain covers, one row per component. Name the component the
task is in, and pass it with `--component`: a component is a filing cabinet inside this skill, not a
skill of its own, so the search still runs in the domain you already loaded. `lucid components
<domain>` prints which components have a guide and which are still empty.

Two to five words, naming the technique rather than the situation. The hits carry the guide in
the id, so the search routes as well as retrieves.

When the request arrived as a symptom rather than a technique — "it charged my customer twice" —
run `lucid symptoms "<the symptom>"` first. It matches only the guides' trigger conditions, so it
is precise, and it is the only search that works before the mechanism has a name.

### 2. Retrieve

```sh
lucid retrieve ai-engineering/tool-design#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

MCP is at revision 2026-07-28: stateless, per-request capability negotiation, no `Mcp-Session-Id`, no `initialize` handshake. OWASP's LLM list is the 2026 edition. Structured Outputs guarantees adherence for completed, non-refusal output only.

## Boundaries

Out of scope here: the service hosting the model is `backend`; injection as a class is `security`.
