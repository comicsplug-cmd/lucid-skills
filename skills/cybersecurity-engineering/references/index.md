# Reference Index — Cybersecurity

The book behind the index. Nothing here is loaded automatically: `SKILL.md` is the index, this
file is the map, and a subdomain directory is loaded only when the task enters that subdomain.

## Subdomains

| Subdomain | Directory | Files | ~Tokens |
|---|---|---|---|
| Threat Modeling | `references/threat-modeling/` | 1 | 850 |
| Triage | `references/triage/` | 1 | 850 |

Total: **~1700 tokens** across 2 file(s) in 2 subdomain(s).

## Files

| File | Contents | Load when | ~Tokens |
|---|---|---|---|
| `references/threat-modeling/threat-modeling.md` | Data-flow diagrams, trust boundaries, STRIDE table, attack trees, ranking, control mapping, residual risk | Building or reviewing a threat model | 850 |
| `references/triage/triage-and-response.md` | Vulnerability triage, CVSS caveats, supply chain policy, secret leak, incident severity and containment | Triaging a finding or handling an incident | 850 |

## Loading rule

Load one subdomain directory at a time, and only when the current task enters it. Loading every
reference to "be safe" defeats the index/book split and consumes the context the skill exists to
protect. If two subdomains are needed, load two.
