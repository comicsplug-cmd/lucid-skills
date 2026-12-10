---
type: knowledge
kind: example
url: https://keepachangelog.com
---

# Worked example: a note a reader can act on

```
## 3.2.0 - 2026-12-10

### Breaking
- `lucid search` now returns `count` = total matches, not the returned rows.
  Old: count == len(results).  New: count >= len(results).
  Migration: use `returned` for the page size.
  `count` keeps its old value until 2027-03-01, then changes.

### Added
- `lucid retrieve <target>#<section>` returns one section with a token estimate.

### Fixed
- A search for "dialog modal" no longer returns zero results.
```

Breaking first, then added, then fixed. A breaking entry carries the old
signature, the new one, a translation sample and the date the old one stops
working.

<https://keepachangelog.com>

Cited by [Release Notes](../../Release Notes.md).
