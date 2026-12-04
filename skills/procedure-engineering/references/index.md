# Reference Index — Procedure Engineering

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Planning | `references/planning/` | 2 | 1050 |
| Rendering | `references/rendering/` | 1 | 800 |
| Reporting | `references/reporting/` | 1 | 500 |
| Workflow | `references/workflow/` | 1 | 900 |

Total: **~3250 tokens** across 5 file(s) in 4 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/planning/planning-approval.md` | Task classification matrix, approval-request template, what "explicit approval" means | Deciding whether to proceed or wait | 500 |
| `references/planning/risk-rollback.md` | Risk register fields, blast-radius assessment, rollback plan patterns | A change is destructive or hard to reverse | 550 |
| `references/rendering/checklist-renderer.md` | State-file schema, status table, renderer contract, CLI reference | Writing state, rendering, or debugging the checklist | 800 |
| `references/reporting/reporting.md` | Final-report structure, verified/unverified/descoped vocabulary | Writing the closing report | 500 |
| `references/workflow/workflow.md` | The fifteen steps expanded, with per-step outputs and phase gates | You are executing, resuming, or auditing a task | 900 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
