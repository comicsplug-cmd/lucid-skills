---
name: classifier
description: |
  Always loaded. Reads a request and names the one skill that can best accomplish it, from an
  index of what every installed skill and every domain can do. Load this first on any task —
  code, documents, design, research, marketing, data, tooling — and whenever more than one
  skill could apply. It routes; it does not do the work.
---

# Classifier

Read the request. Name the skill. Load it. Stop routing.

## Domain skills

Each is its own skill. Pick by the capability the task needs, not by the technology named.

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
| `language` | evaluation, patterns, precision, register, voice |
| `marketing` | brand, campaign, messaging, positioning, segmentation |
| `product-management` | appetite, discovery, outcomes, prioritisation, problem framing, specs |
| `paid-ads` | bidding, budget pacing, campaign structure, creative testing, targeting |
| `qa-testing` | flaky, integration, strategy, test doubles, unit tests |
| `seo` | content, indexing, intent, keyword clusters, on-page, technical |
| `security` | authentication, authorization, dependency risk, input validation, secrets, threat modelling |
| `technical-documentation` | forms, maintenance, reference, structure, style |
| `technical-research` | citation, source triage, triangulation, uncertainty, version check |
| `ui` | colour, components, design systems, layout, typography, visual hierarchy |
| `ux` | information architecture, interaction design, journeys, research, usability |
| `web` | accessibility, hydration, performance, rendering strategy, state and data |

## Other skills

| skill | takes |
|---|---|
| `modern-web-guidance` | a named HTML/CSS/JS API; is it Baseline |
| `deep-research` | an open question → a sourced report |
| `web-access` | live web: search, read a page, log in, social |
| `web-scraper` | bulk extraction across many pages |
| `citation-manager` | references and citation format |
| `browser-use` | drive a browser: forms, screenshots, UI tests |
| `chrome-extensions` | a Manifest V3 extension |
| `mcp-builder` | an MCP server |
| `impeccable` | a web UI where visual quality is the point |
| `unslop` | an existing UI that looks AI-generated, to redesign it |
| `forma` | 3D polyhedral models |
| `github-cli` | GitHub through `gh` |
| `gog` | Gmail, Calendar, Drive, Sheets, Docs |
| `obsidian` | notes in a vault |
| `obsidian-cli` | Obsidian from the command line |
| `skill-creator` | writing or updating a skill |
| `skill-vetter` | vetting a skill before install |
| `task-alignment` | a rough idea needing scope |

## Rules

1. Activate **one** primary skill per request. Load it, then work from it.
2. Activate a secondary skill only if it changes the output. Maximum three.
3. Two candidates: pick the one whose output the user would read.
4. A named API or browser feature → `modern-web-guidance`, not `web`. The domain is the layer above.
5. Find something out → research group. Build something → build group. Operate a tool → tools group.
6. Unclear which domain fits: ask one clarifying question rather than loading two.
7. Inside a domain skill, load the smallest unit — a search hit and one section, not a guide.
8. This page has no answers in it.
