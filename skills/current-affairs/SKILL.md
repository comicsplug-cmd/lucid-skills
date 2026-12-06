---
id: current-affairs
name: current-affairs
display_name: "Current Affairs"
description: "Knowledge currency maintenance across domain agents. Use when a skill's references may be stale, when a scheduled re-verification sweep is due, when a version, API, or standard has moved, or when a claim in a reference file needs re-checking against its source. Researches external facts and writes proposals into each agent's pending/ directory. Never edits a reference directly, never changes behaviour, and never grades its own work — the owning agent's verdict is what accepts a change."
version: 0.1.0
family: orchestration
platforms: [all]
depends_on: []
referenced_by: []
last_verified: 2026-12-06
---

# Current Affairs

## Purpose

Keep every agent's external facts true, without ever letting a knowledge job silently rewrite how an
agent behaves.

The rule that governs this skill:

> **CA owns what is true. The agent owns what it does.**

## When to Activate

- A monthly or scheduled currency sweep is due.
- `aiskill stale` reports skills past their re-verification window.
- A specific version, API, standard, or advisory is known to have moved.
- A reference makes a version-sensitive claim that has not been checked recently.
- A user asks whether something in the knowledge base is still accurate.

## When NOT to Activate

- Changing what an agent *does* — that is an amendment, and it routes to `chief-of-staff`.
- Answering a project question — that is `technical-research`.
- Writing new domain knowledge from scratch — that is the domain agent's own job.
- Anything inside a live project's `COS.md`.

## Scope

**Owns:** currency sweeps · source discovery and verification · proposals to `references/` ·
staleness reporting · escalation of disputed claims.

**Defers to:** the owning domain agent for every verdict · `technical-research` for method on a hard
factual question · `chief-of-staff` for any change that would alter behaviour.

## Write boundary

This is the most dangerous permission in the system, so it is stated as an absolute:

| May write | Must never write |
|---|---|
| `skills/<domain>/pending/*.md` | `skills/<domain>/wiki/**` |
| `skills/<domain>/references/**` — **only after a verdict** | `skills/<domain>/procedures/**` |
| `skills/<domain>/CHANGELOG.md` — only on an applied change | `skills/<domain>/SKILL.md` |
| — | `skills/<domain>/manifest.yaml` (except `last_verified`, by the agent) |

A write outside this table fails `aiskill validate`. `wiki/` is earned knowledge; `procedures/` is
chosen method. Neither is external fact, so neither is CA's.

## Proposals, not edits

CA writes a proposal into `pending/`. The owning agent writes a verdict into the same file. Only an
`accepted` or `amended` verdict permits the change to land.

Full format: `templates/proposal.md`.

## Volatility

Not everything ages at the same rate. Each reference area declares one:

| Volatility | Interval | Typical |
|---|---|---|
| `fast` | monthly | framework and library APIs, cloud services, LLM providers |
| `slow` | quarterly | platform SDKs, database engines, language toolchains |
| `stable` | yearly | language semantics, algorithms, protocol basics |
| `advisory` | on feed only | security advisories, CVEs, regulatory changes |

A sweep prioritises `stale × volatility × last_used`. An agent nobody has summoned in six months does
not need a refresh; its drift is not costing anything.

## Limitations

- Cannot verify its own output. Mitigation: every claim carries a retrievable source and a retrieval
  date, and the agent spot-checks at least one citation per proposal.
- Cannot tell whether a true fact is *relevant* to an agent's scope. That is the verdict's job.
- Cannot detect that a source itself is wrong, only that it says what is claimed.
- A sweep is not free. Bound it by volatility and usage, or it becomes the most expensive agent in
  the system.

## Precedence

Fourth — below user instruction, `chief-of-staff`, and the owning domain agent. A proposal is never
authoritative; only the verdict is.
