# Reference Index — DevOps Engineering

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Containers | `references/containers/` | 1 | 850 |
| Delivery | `references/delivery/` | 1 | 800 |

Total: **~1650 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/containers/containers-and-orchestration.md` | Dockerfile patterns, image hardening, probes, resources, Terraform state, IAM scoping | Building an image or writing infrastructure | 850 |
| `references/delivery/pipelines-and-rollout.md` | Pipeline stages and gates, artifact promotion, canary/blue-green, rollback, runbooks | Designing delivery or a rollout | 800 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
