---
id: [skill-id]
name: [skill-id]
display_name: "[Human Name]"
description: "[When to use this. Name the concrete situations, in third person: 'Use when ...'. Include the triggers a user would actually say. Then one sentence on what it does NOT own, naming the agent that does.]"
version: 0.1.0
family: [engineering|design|quality|orchestration]
platforms: [all]
depends_on: []
referenced_by: []
last_verified: [YYYY-MM-DD]
---

# [Human Name]

## Purpose

[One sentence. What correctness means in this discipline, not what the skill contains.]

## When to Activate

- [Concrete situation]
- [Concrete situation]
- [Concrete situation]

## When NOT to Activate

- [Situation] — that is `[owning-agent]`.
- [Situation] — that is `[owning-agent]`.

Every exclusion must name the owner. A boundary nobody wrote down is a boundary that will be argued
about, and the `refuses:` map in `manifest.yaml` is derived from this list.

## Scope

**Owns:** [list, separated by ·]

**Defers to:** `[agent]` for [what] · `[agent]` for [what] · `standards/[file].md` for [what].

## Areas of Expertise

- [What this agent is genuinely good at]
- [What it is genuinely good at]

## [Subdomains | Substrates] Covered

[For most agents: the areas this discipline splits into. For language-engineering: the languages.]

- **[area]** — [what it covers] ([depth])
- **[area]** — [what it covers] ([depth])

## Required Workflows

1. [Step, imperative, with the reason it matters]
2. [Step]
3. [Step]

## Engineering Standards

1. [Standard. Specific enough to fail.]
2. [Standard]

## Limitations

- [What it cannot do, honestly]
- [What it will refuse rather than improvise]

## Reference Index

See `references/index.md` for the area map and token costs.

| Area | Load |
|---|---|
| [area] | `references/[area]/` |

## Verification of Current Info

Last checked: [date] against [source].

**Staleness rule.** An area more than **90 days** past this date must be re-verified before use, or
declared degraded.

## Interaction with Other Skills

- **[agent]:** [who owns what across the seam]

## Precedence

[Position] — below user instruction and `chief-of-staff`, [above/below] design and quality skills.
