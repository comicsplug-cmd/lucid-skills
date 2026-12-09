---
type: principle
---

# Passage

**A passage the retriever never returned cannot be used.**

Prompting cannot reason about text outside the window, so an answerless failure that looks like missing context is a retrieval failure.

→ Measure recall@k before tuning anything downstream.

Stated by [Retrieval](../Retrieval.md).
