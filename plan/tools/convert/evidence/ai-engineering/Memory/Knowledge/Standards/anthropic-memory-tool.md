---
type: knowledge
kind: standard
url: https://platform.claude.com/docs/en/agents-and-tools/tool-use/memory-tool
---

# Claude Docs: Memory Tool

Client-side memory directory: just-in-time recall, expiration, path traversal protection.

<https://platform.claude.com/docs/en/agents-and-tools/tool-use/memory-tool>

## Locator

> The memory tool lets Claude store and retrieve information across conversations in a directory of memory files.
> — Memory tool, Claude Docs

> Memory supports just-in-time context retrieval. Rather than loading all relevant information up front, an agent records what it learns in memory files and reads them back on demand.
> — Memory tool, Claude Docs

> Periodically delete memory files that haven’t been accessed in a long time.
> — Memory expiration, Claude Docs

> Your implementation must validate every path in every command to prevent directory traversal attacks.
> — Path traversal protection, Claude Docs

> The `/memories` path is a prefix that your handler maps onto real storage, such as a per-user directory or keys in a database.
> — Memory tool, Claude Docs

Cited by [Memory](../../Memory.md).
