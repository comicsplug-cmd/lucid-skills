---
name: classifier
lucid: router
description: |
  Routes a request to one of 23 standalone domain skills. Holds an index of every domain
  and the capabilities it covers, ranks the candidates, and names the component to open.
  Load first on any task, then name one domain and stop.
  Not for: doing the work. It holds no answers and no content of its own.
agent_created: true
---

# Classifier

Read the request. Name one domain. Load that skill. Stop routing.

A domain is chosen by the aspect of the craft the work is in, not by the technology named.
The domain skills are standalone. This index routes to them by name; it never holds their
content and never links into their folders.

## Domains (23)

| Domain | Capabilities | Components | Principles |
|---|---|---|---|
| `ai-engineering` | agent orchestration, tool design, retrieval, context budgeting, memory, structured output, evaluation, guardrails, tracing, cost and latency, model selection | 13 | 52 |
| `analytics` | event tracking, measurement plans, attribution, experimentation and A/B tests, data quality, modelling, reporting, consent | 8 | 40 |
| `android` | lifecycle, state and recomposition, navigation graphs, permissions, notifications, background execution, persistence, networking, app size, testing, accessibility, app security, platform behaviour | 14 | 70 |
| `architecture` | module and service boundaries, contracts, data ownership, integration style, consistency models, scaling, multi-tenancy, failure modes, evolution, ADRs, diagrams | 11 | 55 |
| `backend` | resources, status codes, pagination, filtering, caching, idempotency, concurrency control, rate limiting, resilience, async delivery, file transfer, versioning, errors, observability | 14 | 56 |
| `code-review` | what to read first, how to scope a review, sizing a diff, spotting risky changes, reviewing tests, writing feedback, and preparing a change to be reviewed | 7 | 21 |
| `copywriting` | headlines, hooks, calls to action, landing pages, emails, long-form, microcopy, naming, offers, social posts | 10 | 40 |
| `current-affairs` | sweeping for drift, verifying claims against current sources, checking internal consistency, accepting or rejecting a proposed change | 6 | 15 |
| `database` | schema design, types, indexing, query plans, N+1, transactions, migrations, partitioning, pooling, replication, backup, retention, full-text search | 13 | 65 |
| `devops` | containers, infrastructure as code, configuration, pipelines, rollout and rollback, monitoring, incident response, disaster recovery, cloud cost | 9 | 45 |
| `language` | instruction English, normative words such as shall and may, ambiguity, precision, plain language, register, voice, document structure, translation, prompt structure, and judging whether a text says what it means | 12 | 60 |
| `marketing` | positioning, messaging, segmentation, brand, campaign design, channel mix, content strategy, lifecycle stages, and price as a market signal | 9 | 36 |
| `paid-ads` | account structure, targeting, bidding, budget, creative, feeds, retargeting, conversion measurement | 8 | 32 |
| `product-management` | problem framing, discovery, outcomes, appetite, prioritisation, roadmap, specs, pricing and packaging, stakeholders | 9 | 36 |
| `qa-testing` | unit, integration, end-to-end, exploratory, performance, security and accessibility testing; test data, doubles, flaky suites, and what to test at which level | 11 | 33 |
| `reverse-engineering` | framing the question, decomposing the target, recovering and routing tools, capturing evidence, cross-checking findings, auditing coverage, final verification | 9 | 0 |
| `security` | authentication, authorization, sessions, cloud identity, cryptography, secrets, input validation and injection, output encoding, headers, dependency risk, security logging, threat modelling | 12 | 60 |
| `seo` | intent, keywords, on-page structure, content, links, structured data, technical crawlability, site moves, international and local search, and visibility in AI answers | 11 | 44 |
| `technical-documentation` | structure, tutorials, reference, release notes, forms, style, maintenance, and testing that the docs work | 8 | 32 |
| `technical-research` | search strategy, source triage, triangulation, citation, version checking, synthesis, and stating uncertainty | 7 | 21 |
| `ui` | hierarchy, typography and type scale, colour and contrast, spacing, grid, layout, components and their states, iconography, data display, motion, theming, design tokens, dark mode. Use before choosing how something looks, or before answering from memory. Not for: user flows and research, accessibility conformance audit, or front-end rendering | 11 | 55 |
| `ux` | research, journeys, information architecture, interaction design, content design, prototyping, usability testing, inclusive design, UX metrics | 9 | 36 |
| `web` | rendering strategy, semantics, forms, hydration, client routing, state and data, storage, offline, performance, media, i18n, privacy, client security, accessibility, resilience | 17 | 68 |

## Rules

1. Name one domain, or two when the task genuinely spans them. Load the primary first.
2. Rank by the capability the task needs, not by the technology it mentions.
3. Say which component matched. The component is the smallest unit worth opening.
4. If no domain is a clear fit, name the closest and say why it is weak. Route; do not stall.
5. Open the component, not the whole skill.
6. This skill holds no answers.
