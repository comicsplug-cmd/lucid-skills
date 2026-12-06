# Skill boundaries

Where two agents meet, both will try to own the seam. This file records the seams that matter and
explains how they are enforced.

## The manifests are authoritative

Every agent declares its own boundaries in two places, and these are the source of truth:

- `SKILL.md` → `## When NOT to Activate` and `**Defers to:**` — the prose, for humans.
- `manifest.yaml` → `refuses:` — the same boundaries as `topic → owning-agent`, for machines.

`aiskill validate` fails the build when a `refuses:` owner does not exist or points at the agent
itself. `aiskill deps` renders the whole map.

This file does not restate them, because a restated boundary is a boundary that drifts.

```bash
python3 tools/aiskill/aiskill.py deps      # the map
python3 tools/aiskill/aiskill.py deps --json
```

## Seams are mutual, and that is correct

`aiskill deps` reports **15 mutual boundaries**. They are not cycles to be fixed — they are what a
seam looks like:

| Seam | A owns | B owns |
|---|---|---|
| `backend-engineering` ↔ `database-engineering` | API contract, idempotency above the data | schema, indexes, transactions |
| `backend-engineering` ↔ `devops-engineering` | application configuration semantics | hosting, scaling, rollout |
| `backend-engineering` ↔ `qa-testing-engineering` | the contract being tested | strategy, coverage, gating |
| `database-engineering` ↔ `devops-engineering` | migration content and timing | replication, backup, capacity |
| `database-engineering` ↔ `qa-testing-engineering` | migration content | migration test strategy |
| `cybersecurity-engineering` ↔ `database-engineering` | row-level access policy, encryption at rest | data-at-rest mechanics |
| `cybersecurity-engineering` ↔ `devops-engineering` | threat model, severity thresholds | infrastructure configuration |
| `cybersecurity-engineering` ↔ `technical-research` | whether a deployment is affected | whether an advisory applies at all |
| `language-engineering` ↔ `software-architecture` | language-level structure and idiom | decomposition and contracts |
| `product-management` ↔ `ui-design` | scope and success metrics | visual design |
| `product-management` ↔ `ux-design` | scope and success metrics | journeys, flows, interaction |
| `product-management` ↔ `technical-research` | what a finding means for scope | whether the finding is true |
| `technical-documentation` ↔ `technical-research` | document structure and prose | whether a claim is true |
| `ui-design` ↔ `ux-design` | visual hierarchy, components | flows, states, microcopy |
| `chief-of-staff` ↔ `current-affairs` | any behaviour change | any factual update |

Reading a mutual boundary: **whoever owns the surface at that moment wins on that surface.** The
direction of the arrow is "this agent hands *this topic* to that agent", not "this agent is
subordinate".

## The three seams that need an explicit rule

Most seams resolve by ownership. Three do not, because both sides are domain experts:

**1. `backend` vs `api-integration` on idempotency.**
Backend owns the *pattern*; `api-integration` owns its *application* to a specific vendor's API.
A retry policy that is wrong for Stripe is an integration problem, not a backend one.

**2. `performance` vs `reliability` on a latency SLO.**
Performance owns the *measurement*; reliability owns the *threshold* and the response when it is
breached. "It is slow" is performance. "It is too slow to ship" is reliability.

**3. `accessibility` vs `ui-design` on focus order.**
Accessibility owns the *requirement* (what order, what is reachable); ui-design owns the *visual
implementation* (how it looks when focused). Neither may waive the other's constraint.

Each of these is one line in the relevant `refuses:` map. If a seam is argued about twice, it is
missing from the map — add it there, not here.

## The marketing seams

Twelve marketing agents produce sixteen new seams. The five that get argued about:

| Seam | A owns | B owns |
|---|---|---|
| `marketing-strategy` ↔ `paid-advertising` | channel mix, budget, CAC ceiling | in-account structure, pacing, bids |
| `marketing-strategy` ↔ `market-research` | what a finding means for the plan | whether the finding is true |
| `brand-strategy` ↔ `advertising-copywriting` | promise, proof hierarchy, voice | the line that goes in the ad |
| `seo-engineering` ↔ `content-marketing` | query, intent, required sections | what is worth publishing and how it reads |
| `marketing-analytics` ↔ `paid-advertising` | measurement governance, reconciliation | campaign operation and platform reporting |

Two need an explicit rule, because both sides are domain experts:

**1. `seo-engineering` vs `content-marketing` on what a page says.**
SEO owns the *requirement* (the query, the intent, the sections that must exist). Content owns the
*prose* and whether the piece is worth writing at all. SEO may reject a page that fails the query; it
may not rewrite the article.

**2. `marketing-analytics` vs `paid-advertising` on the number.**
Paid reports what the platform says. Analytics reconciles it against site and CRM data and owns the
number that gets published. When they disagree, both figures are reported with the gap, and the
reconciled figure is the one a decision is made on.

**3. `advertising-copywriting` vs `video-advertising` on the script.**
Copy owns the words and the argument. Video owns the treatment, the shot, and the edit. A line that
cannot be filmed is a copy problem raised at treatment review, not silently rewritten on set.

### The marketing standard

`standards/claims-and-disclosure.md` ranks with the other standards but has one property the others do
not: it can *stop* work. A claim without evidence is not softened, it is refused, and the refusal is
recorded with the missing input named. Every marketing agent cites it, and `aiskill validate` fails if
a marketing `refuses:` entry points at an agent that does not exist.

## Precedence

When two active agents genuinely conflict and no seam resolves it, precedence decides. Highest first:

1. User instruction
2. `chief-of-staff` — sequencing, gating, reporting only, never technical content
3. The active domain engineering agent
4. The active design or quality agent
5. Project `brand/` assets
6. `standards/`

Generic model knowledge is **not a level**. It is the default when nothing above applies, which is
why a recalled API signature loses to any written source.

## When CoS must arbitrate

CoS does not decide *which technical answer is correct*. It decides *who decides*, and records it:

- A contract question → the contract owner.
- An implementation question inside a module → that module's agent.
- Two agents claiming one area → `refuses:` decides; if it does not, the manifest is defective.
- Neither owns it → CoS assigns an owner and writes an ADR.

An unwritten decision is re-litigated every session, which is why the ADR line is not optional.
