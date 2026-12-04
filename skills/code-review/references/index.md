# Reference Index — Code Review

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Technique | `references/technique/` | 1 | 800 |
| Verification | `references/verification/` | 1 | 750 |

Total: **~1550 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/technique/review-order-and-severity.md` | Reading order, severity taxonomy, per-layer checklists, what to skip | Structuring any review | 800 |
| `references/verification/verification-and-comments.md` | Evidence gate, comment templates, disagreement handling, approval criteria | Writing comments or deciding | 750 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
