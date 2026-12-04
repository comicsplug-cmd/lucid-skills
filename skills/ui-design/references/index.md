# Reference Index — UI Design

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Components | `references/components/` | 1 | 650 |
| Layout | `references/layout/` | 1 | 700 |

Total: **~1350 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/components/component-spec.md` | The state matrix, anatomy template, variant rules, focus and disabled treatment | Specifying a component | 650 |
| `references/layout/hierarchy-and-layout.md` | Hierarchy levers ranked by reliability, grid and spacing rhythm, responsive reflow patterns, density | Composing a screen, or a screen that reads flat | 700 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
