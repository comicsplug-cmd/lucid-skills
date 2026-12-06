# Reference Index — Product Design

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Framing | `references/framing/` | 1 | 700 |
| Metrics | `references/metrics/` | 1 | 750 |

Total: **~1450 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/framing/problem-framing.md` | Problem statement construction, user segmentation, evidence tiers, story mapping, the one-page brief | A request is vague or solution-shaped | 700 |
| `references/metrics/metrics-and-prioritization.md` | Metric and counter-metric design, goodharting, RICE/WSJF/MoSCoW with failure modes | Choosing a metric or ordering work | 750 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
