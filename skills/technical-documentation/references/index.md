# Reference Index — Technical Documentation

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Maintenance | `references/maintenance/` | 1 | 700 |
| Types | `references/types/` | 1 | 850 |

Total: **~1550 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/maintenance/maintenance.md` | Ownership, review dates, docs-as-code, link checks, duplication, when to delete | Setting up or auditing a docs set | 700 |
| `references/types/doc-types.md` | The four reader needs, templates for README, ADR, runbook, API reference, changelog | Choosing or drafting a document | 850 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
