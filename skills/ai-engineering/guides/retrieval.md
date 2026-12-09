---
id: retrieval
component: retrieval
domain: ai-engineering
summary: Evaluate retrieval before generation, because a missing document is not a prompting problem.
load_when: Building or debugging RAG, or answers are wrong in ways that look like missing context — "it makes up answers about my documents".
bends_when: the answer is absent from the corpus — better retrieval returns the nearest wrong chunk and the model grounds on it
sources: [rag-lewis, mcp-spec]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**A passage the retriever never returned cannot be used.** Prompting cannot reason about text outside the window, so an answerless failure that looks like missing context is a retrieval failure. → Measure recall@k before tuning anything downstream.

**Embeddings match paraphrase, not identifiers.** Error codes and function names are exact tokens, and they are common in technical questions. → Run a lexical retriever alongside the vector one.

**Recall and precision are different stages.** The first stage casts a wide net; asking it to be precise too fills the window with near-duplicates. → Rerank the shortlist down before the model reads it.

**An index is a derived copy of the source.** Rebuilding it must reproduce the same truth, or the two disagree and nobody knows which is authoritative. → Keep the source text authoritative and the index disposable.

## What good looks like

Retrieval is measured on its own, and you can say which stage lost the answer: the chunker, the first
stage, the reranker, or the prompt.

## How to

1. Measure recall@k on real questions before tuning anything downstream. If the passage is not in the top
   k, no prompt fixes it — you are asking the model to reason about text it never saw.
2. Chunk at section boundaries, 300–700 tokens, and carry the parent heading into every chunk. A chunk
   beginning "It also accepts an optional timeout" is unreadable without the title above it.
3. Run two retrievers and merge: BM25 for exact tokens (error codes, function names, identifiers) and
   embeddings for paraphrase. Identifier queries are exactly where vectors fail, and they are common in
   technical work.
4. Rerank the top 20–50 down to 3–5. The first stage optimises recall; the reranker optimises precision.
   Skipping the reranker is how five near-duplicate chunks fill the window.
5. Return a shortlist with id and summary, let the model choose, then fetch the full section. A model
   picking from nine 40-token summaries beats one reading nine full documents.
6. Keep the source text authoritative and the index derived. A retrieval index that cannot be rebuilt from
   files is a second copy of the truth, and the two will disagree.

## Worked example

| Stage | In | Out | Recall |
|---|---|---|---|
| BM25 | 4,000 sections | 50 | 0.71 |
| embeddings | 4,000 sections | 50 | 0.68 |
| merged | 100 candidates | 20 | 0.94 |
| reranked | 20 | 5 | 0.91 @5 |

The merge is what bought the recall: each retriever alone missed cases the other found. The reranker then
made the top 5 usable at 650 tokens instead of 2,600.

## Variations

- **Query rewriting** before retrieval when the user's phrasing is far from the corpus vocabulary — but
  measure it, because it also drifts away from the literal identifier the user typed.
- **Parent-document retrieval**: embed small chunks for precision, return the enclosing section for
  context.
- **Metadata filters** applied before the vector search, not after, so the top k is drawn from the eligible
  set rather than filtered down to two results.
- **Graph edges** between sections for "what else relates to this", which a similarity score cannot express.

## Where this bends

Assumes the answer is in the corpus. When it is not, better retrieval returns the nearest wrong chunk with higher
confidence and the model grounds on it — which is worse than retrieving nothing. `rag-lewis`

## Signals you got it wrong

- Adding documents makes answers worse — the retriever is now finding more plausible wrong ones.
- Vector-only search that misses an exact error string the user pasted.
- A chunk that begins mid-table, or mid-sentence, with no heading.
- End-to-end scores with no retrieval metric, so every regression looks like a prompt problem.
