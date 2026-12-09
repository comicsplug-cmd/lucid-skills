---
type: principle
---

# Client Store

**IndexedDB is the only client store with indexes and transactions.**

Records, blobs and megabyte-scale data cannot be squeezed into a synchronous string store without serialising on every keystroke.

→ Use IndexedDB for structured data and localStorage only for small key-values.

Stated by [Storage](../Storage.md).
