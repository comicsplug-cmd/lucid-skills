---
id: memory
component: memory
domain: ai-engineering
summary: Persist facts with a lifetime and a delete path, not transcripts, and retrieve history by relevance once it outgrows the window.
load_when: A chat feature needs to remember the user across sessions — "it forgot what I told it yesterday".
bends_when: the user expects to be forgotten — memory that survives a deletion request is a compliance failure, not a feature
sources: [rag-lewis, mcp-spec, lilianweng]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A fact survives its context; a turn does not.** "Prefers TypeScript" is still true next month, while "mentioned TypeScript in turn 4" is a transcript that decays. → Store facts with an owner and a lifetime rather than transcripts.

**Forgetting is a schema property, not a cleanup job.** A record that has no deletion path cannot honour a request to be forgotten. → Define the TTL, the update path and the deletion path before the first write.

**The window is not the memory.** Once history outgrows the context, recency is a poor proxy for relevance. → Retrieve by relevance and keep recency as a tiebreaker.

**An access control in the prompt is not an access control.** A sentence asking the model to keep users separate does not change which keys it can read. → Scope by user and workspace in the store key.

## What good looks like

A new turn carries the facts it needs and not the transcript it does not. Every stored fact has an owner, a lifetime and a way to be corrected or deleted. Nothing about one user can surface in another's turn.

## How to

1. Separate three lifetimes: conversation state (this session), durable user facts (across sessions), retrieved knowledge (per query). They belong in different stores with different rules.
2. Store facts, not turns. "Prefers TypeScript" is a fact; "the user mentioned TypeScript in turn 4" is a transcript that will be wrong in a month.
3. Summarise as the transcript grows and keep the summary plus the last few turns verbatim. Resending the full history is the default failure, and it fails quietly by getting more expensive and less accurate.
4. Retrieve history by relevance once it exceeds the window — embed turns, fetch the ones matching the current query, and keep recency as a tiebreaker rather than the rule.
5. Define forgetting before writing: a TTL per fact class, deletion on request, and an update path for a wrong fact. Memory that can only be written becomes a source of confident errors.
6. Make writes explicit — a tool the model calls, or a rule you can read. Inferring a fact from every message accumulates noise nothing ever cleans.
7. Scope by user and by workspace in the key, not in the prompt. A prompt-level instruction is not an access control.

## Worked example

```json
{
  "user_id": "u_812",
  "facts": [
    { "key": "editor", "value": "neovim", "source": "explicit", "expires": null },
    { "key": "timezone", "value": "Europe/Berlin", "source": "inferred", "expires": "2027-06-08" }
  ]
}
```

`source` and `expires` are what make a wrong fact findable and a stale one harmless.

## Variations

- **Structured profile plus vector store** — the profile answers "who is this", the vectors answer "what did we discuss". One store doing both does neither well.
- **Per-agent memory** stops one agent's scratch notes leaking into another's reasoning, at the cost of re-establishing context at each hop.
- **Session-only memory** is the right default for sensitive domains; the feature is weaker and the blast radius is zero.
- **Corrections need precedence**: an explicit user correction outranks an inferred fact, permanently, or the system re-learns the wrong thing.

## Where this bends

Assumes memory is a feature. Where the user expects to be forgotten, memory that survives a deletion request is a compliance failure, and the schema has to support forgetting. `mcp-spec`

## Signals you got it wrong

- The whole transcript in every prompt, and a bill that grows with conversation length.
- A memory the user can create but cannot see, edit or delete.
- One user's preference appearing in another user's answer.
- A summary that has drifted from what was actually said, with no way back to the source turns.
- Facts inferred from a single sarcastic message, stored permanently.
