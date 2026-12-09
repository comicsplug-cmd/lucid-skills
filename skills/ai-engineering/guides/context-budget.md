---
id: context-budget
component: context-budget
domain: ai-engineering
summary: Assemble the context and state its cost, instead of accumulating it and hoping.
load_when: Quality drops as a thread grows, or cost per request is climbing — "it forgets what we talked about earlier".
bends_when: the provider bills cached tokens differently from fresh ones — a budget in tokens is not a budget in money
sources: [anthropic-tools, mcp-spec, anthropic-eng]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**A context window is a budget you can itemise.** Every token in a request was put there by some decision, and only some of those decisions were deliberate. → Name the cost of system, tools, retrieved text and history before tuning any of them.

**Prefix caching has a boundary at the first volatile token.** A timestamp near the top invalidates everything after it, so a long shared prefix can cost less than a short changing one. → Order stable content first and volatile content last.

**Retrieval is cheaper than reading.** Five relevant sections answer a narrow question for a fraction of the whole document and put the answer where the model can see it. → Retrieve the passage and leave the document behind.

**An agent loop pays for its own history.** Each step resends the accumulated thread, so total cost grows faster than the step count. → Cap tool output at the source and summarise at a boundary.

## What good looks like

You can name the token cost of every part of a request — system, tools, retrieved text, history — and
each part is there because something decided to put it there.

## How to

1. Count the parts before tuning any of them. Tools are not free: passing any tool adds roughly 286 tokens
   of system prompt on Claude, and 406 when the caller forces a tool call, before the schemas themselves.
2. Order the request for caching: stable content first (system prompt, tool definitions, few-shot
   examples), volatile content last (retrieved documents, the user turn). A change anywhere in the prefix
   invalidates the cache for everything after it.
3. Retrieve rather than stuff. Five sections at 130 tokens answer a narrow question in 650; the whole
   document costs 700 and buries the answer in the middle.
4. Summarise history at a boundary, keeping the last few turns verbatim. A summary loses the referents
   that "that one" and "the second option" point at.
5. Watch per-turn growth in an agent loop. Each iteration appends a tool result and resends the whole
   thread, so total cost grows with the square of the step count.
6. Cap tool output at the source: truncate with an explicit marker and a handle to fetch more. A 50k-token
   dump is the model paying to read a page it will not use.

## Worked example

| Part | Tokens | Why it is there |
|---|---|---|
| system prompt | 380 | role, output contract |
| 4 tool schemas | 620 | the only documentation the model has |
| retrieved sections | 650 | 5 hits, chosen by the retriever |
| history (6 turns) | 900 | the last two are verbatim, the rest summarised |
| user turn | 40 | the question |

2,590 tokens, of which 1,000 are cacheable across requests. The retrieved 650 is the only part that
changes per question.

## Variations

- **Long-context models** for a single large artefact — a whole repository, one contract. Retrieval still
  wins for repeated questions over the same corpus, because it is cheaper and more precise.
- **Sub-agents** with their own window: the child reads 40k tokens, returns 300. The parent never pays for
  the reading.
- **Prompt caching** priced per provider, usually cheaper to write once than to re-send. Measure the hit
  rate rather than assuming it.

## Where this bends

Assumes tokens are the unit. Providers bill cached tokens differently from fresh ones, so a budget in tokens is not a budget in money and the cheap prompt is the long one that caches. `anthropic-tools`

## Signals you got it wrong

- The same document retrieved twice in one thread.
- Context grows every turn and nobody can say what is in it.
- Truncation that silently removed the answer, with no marker saying so.
- A tool schema nobody calls, costing tokens on every request.
