# Reference Index — Web Engineering

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Performance | `references/performance/` | 1 | 800 |
| Rendering | `references/rendering/` | 1 | 750 |

Total: **~1550 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/performance/performance-and-security.md` | LCP/INP/CLS mechanics, asset and font strategy, XSS, CSP, cookie flags | Performance or hardening work | 800 |
| `references/rendering/rendering-and-hydration.md` | Strategy per route, streaming, islands, hydration mismatch causes, data fetching placement | Choosing how a route renders | 750 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
