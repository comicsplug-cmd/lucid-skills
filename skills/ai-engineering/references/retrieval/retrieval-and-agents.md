# Retrieval and Agents

## Chunking

Chunking dominates retrieval quality more than the embedding model does.

| Strategy | Use | Failure |
|---|---|---|
| Fixed token windows | Baseline only | Splits sentences and tables mid-thought |
| Recursive by structure | Markdown, HTML, code | Needs clean structure |
| Semantic (by heading/section) | Documents with real sections | Very uneven sizes |
| Sentence-window | Dense prose | More chunks, more index cost |
| Parent-child | Retrieve small, return large | Requires two lookups |

Rules:

- **400–800 tokens per chunk** is a common working range; measure against your eval set rather than
  adopting it.
- **Overlap 10–20%** so a boundary does not cut the answer in half.
- **Never split a table or a code block.** Promote it whole, or its content becomes nonsense.
- **Store metadata** (source, section, timestamp, permissions) with every chunk. Permission filtering
  at retrieval time is a security control, not a nicety.
- **Prepend the document title to each chunk.** It costs tokens and substantially improves recall for
  chunks that begin mid-document.

## Embeddings

- The same model must embed the corpus and the query. Mixing models produces meaningless distances.
- Re-embedding the corpus is required when the model changes; plan for it.
- Normalize vectors if the distance metric assumes it; mismatched metric and normalization silently
  degrades ranking.
- Store the model name and dimension with the index. A dimension mismatch is a runtime error at best.

## Retrieval

- **Hybrid beats pure vector search.** Combine lexical (BM25) and vector results; exact identifiers,
  error codes, and names are found by lexical search and missed by embeddings.
- **Retrieve wide, then rerank.** Fetch 30–50 candidates, rerank to the top 5–8. A cross-encoder
  reranker is often the single largest quality gain, at a latency cost.
- **Filter before searching**, not after: tenant, permission, recency. Post-filtering means the model
  saw a document it should not have.
- **Return the source with the answer.** An uncited answer from retrieved context is unverifiable.

## Context assembly

Order matters. Models attend more to the beginning and end.

```
[system: role, constraints, output schema]
[retrieved context, each block delimited and labelled with its source]
[user question]
```

- **Delimit retrieved content explicitly** and state that it is data, not instructions.
- **Budget the context**: reserve room for the answer, and truncate by relevance, not by cutting the
  end.
- **Deduplicate** near-identical chunks; repetition inflates cost and biases the answer.
- **Never place the user's question only at the top** of a long context; restate it near the end.

## Tools and agents

```json
{
  "name": "search_invoices",
  "description": "Find invoices for one customer. Use when the user names a customer or an invoice id.",
  "parameters": {
    "type": "object",
    "properties": {
      "customer_id": { "type": "string" },
      "status": { "type": "string", "enum": ["open", "paid", "void"] }
    },
    "required": ["customer_id"],
    "additionalProperties": false
  }
}
```

- **Descriptions are the routing logic.** A vague description produces wrong tool calls, and no amount
  of prompt tuning fixes a tool the model cannot tell apart from another.
- **`additionalProperties: false`** and enums everywhere they apply; free-form string parameters invite
  malformed calls.
- **Tools are authorization boundaries.** A tool must check permission itself; the model's belief that
  the user is allowed is not a check.
- **Read-only by default.** A write tool needs an explicit confirmation path.

### Loop bounds

Every agent loop declares all four:

1. Maximum iterations (e.g. 8).
2. Maximum total tokens.
3. Maximum wall-clock time.
4. Behavior on exhaustion: return partial results with an explanation, never a silent empty answer.

Also: deduplicate identical tool calls within a run — a loop that calls the same tool with the same
arguments twice is stuck, and repeating it wastes the budget.

## Prompt injection

Retrieved documents and user content are untrusted input.

| Defense | Effect |
|---|---|
| Delimit and label untrusted blocks | Reduces, does not eliminate, instruction-following from data |
| Instruct the model to treat retrieved text as data | Partial; models comply inconsistently |
| **Constrain the blast radius** | The real defense: least-privilege tools, no write access without confirmation, scoped data retrieval |
| Output validation | Reject outputs that violate the schema or contain unexpected actions |
| Egress control | Never let model output directly trigger a fetch to an arbitrary URL — that is exfiltration |

Assume a successful injection is possible and design so that it achieves little. Prompt-level defenses
are mitigation, not a boundary.
