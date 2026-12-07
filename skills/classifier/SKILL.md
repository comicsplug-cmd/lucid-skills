---
name: classifier
description: |
  Always loaded. Reads a request and names up to three skills from an index of what each
  installed domain can do, ranked by relevance. Load this first on any task — code,
  documents, design, research, marketing, data, tooling — and whenever more than one
  skill could apply. It routes; it does not do the work.
---

# Classifier

Read the request. Rank the skills. Load the first one. Stop routing.

## Domain skills

Each is its own skill. Rank by the capability the task needs, not by the technology named.

| domain | capabilities |
|---|---|
| `ai-engineering` | agent safety, context budget, evaluation, retrieval, structured output, tool design |
| `analytics` | attribution, data quality, event tracking, measurement plans, reporting |
| `android` | background work, lifecycle, persistence, platform target, recomposition, state |
| `architecture` | adr, boundaries, contracts, data ownership, diagrams, evolution |
| `backend` | async delivery, errors, idempotency, observability, pagination, resilience, resources, status codes, versioning |
| `code-review` | author, feedback, reading, scope, size |
| `copywriting` | calls to action, email, headlines, hooks, landing pages |
| `current-affairs` | acceptance, drift, proposals, recheck sweeps, source verification |
| `database` | indexing, migrations, n plus one, query plans, schema design, transactions |
| `devops` | config, containers, incident response, pipelines, rollout |
| `language` | ambiguity, controlled language, evaluation, patterns, precision, prompt structure, register, requirement wording, voice |
| `marketing` | brand, campaign, messaging, positioning, segmentation |
| `paid-ads` | bidding, budget pacing, campaign structure, creative testing, targeting |
| `product-management` | appetite, discovery, outcomes, prioritisation, problem framing, specs |
| `qa-testing` | flaky, integration, strategy, test doubles, unit tests |
| `seo` | content, intent, keyword clusters, on-page, technical |
| `security` | authentication, authorization, dependency risk, input validation, secrets, threat modelling |
| `technical-documentation` | forms, maintenance, reference, structure, style |
| `technical-research` | citation, source triage, triangulation, uncertainty, version check |
| `ui` | colour, components, design systems, layout, typography, visual hierarchy |
| `ux` | information architecture, interaction design, journeys, research, usability |
| `web` | accessibility, hydration, performance, rendering strategy, state and data |

## Re-added tool skill

The host installed `obsidian` when the user attached the Obsidian skill on 2026-12-07.

| skill | takes |
|---|---|
| `obsidian` | Obsidian vaults through the official `obsidian` CLI |

## The request names an outcome, not a mechanism

Most requests arrive from someone who wants a result and does not build
software. "It charged my customer twice" is a complete description of what they
want fixed and contains none of the corpus's vocabulary. Searching their words
finds nothing, because no guide is written in them.

Restate the request as a capability before ranking. `SYMPTOMS.md` holds the
translation — what arrives, and the word to search for. Read it when the request
describes a symptom, and skip it when the request already names the mechanism.

Then search the mechanism, and say which mechanism you inferred, in one line,
in the user's terms. That line is how a wrong guess costs one sentence instead
of one answer.

## Rules

1. Name **up to three** skills, ranked: primary, secondary, tertiary. Load the primary and work from it.
2. Rank by degree of relevancy — how closely the task's needed capability matches the domain's listed
   capabilities. Do not rank by keyword frequency or by which description has more matching words.
3. Give one short reason for each named skill. The reason names the capability that matched.
4. If no candidate is a clear fit, still name the best one and say why it is weak. Route; do not stall.
5. Add a secondary or tertiary skill only when it would change the output. Omit weak ones rather than
   filling three slots.
6. Use a clarifying question only when the user's goal itself is ambiguous — not when the routing is
   merely uncertain.
7. Inside the loaded skill, load the smallest unit: a search hit and one section, not a whole guide.
8. This page has no answers in it.
