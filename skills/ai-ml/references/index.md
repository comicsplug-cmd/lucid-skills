# Reference Index — AI/ML Engineering

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Evaluation | `references/evaluation/` | 1 | 800 |
| Retrieval | `references/retrieval/` | 1 | 850 |

Total: **~1650 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/evaluation/evaluation-and-operations.md` | Eval set construction, judges and their bias, CI regression, token budgets, fallback design | Measuring quality or controlling cost | 800 |
| `references/retrieval/retrieval-and-agents.md` | Chunking, embeddings, hybrid search, reranking, context assembly, tool schemas, loop bounds, prompt injection | Building RAG or an agent | 850 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
