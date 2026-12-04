# Reference Index — Branding

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Contrast | `references/contrast/` | 1 | 600 |
| Ingestion | `references/ingestion/` | 1 | 700 |
| Tokens | `references/tokens/` | 1 | 800 |

Total: **~2100 tokens** across 3 file(s) in 3 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/contrast/contrast-math.md` | WCAG relative luminance and ratio, worked examples, common failure patterns | A contrast check failed or a value is disputed | 600 |
| `references/ingestion/ingestion.md` | How to capture an existing brand, sampling method, inconsistency handling | Mode is "existing assets" | 700 |
| `references/tokens/token-taxonomy.md` | The two-layer model, naming grammar, full token list, extension rules | Designing or extending a token set | 800 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
