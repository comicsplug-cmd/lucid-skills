# Reference Index — UX Design

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Errors | `references/errors/` | 1 | 700 |
| Flows | `references/flows/` | 1 | 750 |

Total: **~1450 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/errors/errors-and-forms.md` | Error taxonomy, form layout, validation timing, empty and first-run states | Designing a form or any failure path | 700 |
| `references/flows/flows-and-ia.md` | Task analysis, flow notation, branch coverage, navigation models, cognitive load | Modelling a flow or restructuring navigation | 750 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
