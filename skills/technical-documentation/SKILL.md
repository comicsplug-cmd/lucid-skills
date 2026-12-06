---
id: technical-documentation
name: technical-documentation
display_name: Technical Documentation
description: "Document architecture and authoring. Use when writing a README, an architecture decision record, a runbook, an API reference, a tutorial, or a changelog; when deciding what documentation a project actually needs; when existing docs are sprawling, duplicated, or stale; or when setting a maintenance policy for docs. Chooses the document type for the reader's need, then structures it. Does not own prose rules or brand voice."
version: 0.1.0
family: quality
platforms: [all]
depends_on: []
referenced_by: [procedure-engineering, research-verification]
last_verified: 2026-12-03
agent_created: true
---

# Technical Documentation

## Purpose

Give each reader the document that answers their question, and keep it true. Most documentation failure
is not bad prose — it is the wrong document type, or a document nobody owns.

## When to Activate

- Writing a README, guide, reference, ADR, runbook, or changelog.
- Deciding what documentation a project needs, or what to delete.
- Existing docs are duplicated, contradictory, or describe a previous architecture.
- Setting a docs structure, ownership model, or review cadence.
- A support question reveals a documentation gap.

## When NOT to Activate

- Prose mechanics — active voice, sentence length, code block conventions: `../../standards/documentation.md`.
- Voice and tone for user-facing product copy — that is `ui-design`'s `voice.md`.
- The content of an API contract — that is `backend-engineering`.
- The exact commands in a runbook — that is `devops-engineering`; this skill structures them.
- Marketing copy, landing pages, or release announcements.

## Scope

**Owns:** document type selection · information architecture for docs · structural templates ·
audience definition · maintenance policy and ownership · changelog and ADR conventions · link
integrity · the decision to delete a document.

**Defers to:** `../../standards/documentation.md` for prose rules · `ui-design` for product voice ·
`backend-engineering` for API semantics · `devops-engineering` for runbook procedures · `technical-research` for whether a
claim is true · domain skills for technical accuracy.

## Areas of Expertise

- The four documentation needs — learning, doing, looking up, understanding — and why mixing them in
  one document serves none.
- README as a decision surface: does this project solve my problem, in the first screen?
- ADRs that record the constraint, not just the choice.
- Runbooks written for a tired person at 3am.
- Changelogs for readers rather than committers.
- Recognizing documentation that should be deleted rather than fixed.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Doc types** — Tutorial, how-to, reference, explanation
- **Structure and templates** — README, ADR, runbook, API reference, changelog
- **Audience targeting** — Reader state and the moment of need
- **Staleness management** — Ownership, review dates, docs-as-code, deletion

## Required Workflows

1. **Name the reader and the moment.** "A developer evaluating whether to adopt this" and "an operator
   whose alert just fired" need different documents.
2. **Choose the type** from the reader's need, not from habit. Detail: `references/types/doc-types.md`.
3. **Outline before writing.** Headings should read as the argument. If the outline is incoherent, the
   prose will be too.
4. **Write the answer first.** Every document opens with what it is for and what the reader can do after
   reading it.
5. **Verify the examples run.** An untested example rots silently and costs a reader an afternoon.
6. **Check the links.** Broken relative links are a build failure, not a cosmetic issue.
7. **Assign an owner and a review date.** Detail: `references/maintenance/maintenance.md`.

## Engineering Standards

1. **One type per document.** A tutorial with a reference appendix is two documents that will diverge.
2. **The answer comes first.** Background after the answer, never before.
3. **Every code example is runnable and was run.** State the version it was run against.
4. **Every document has an owner and a review date.** Unowned documentation is unmaintained by
   definition.
5. **Link instead of duplicating.** Two copies of a fact is one copy that is wrong.
6. **Version-scoped claims name the version** (`../../standards/research.md` §3).
7. **Delete rather than archive.** A document describing a removed feature is worse than no document;
   it is a trap with a table of contents.
8. **Changelogs address the reader**: what changed for them, not which files moved.
9. **ADRs record the constraint and the rejected options.** A record of the decision alone cannot be
   re-evaluated when the constraint changes.
10. **Docs live with the code** and change in the same commit as the behavior they describe.

## Limitations

- Cannot verify technical accuracy without the domain skill or a run; it structures, it does not
  certify.
- Cannot judge whether a feature should be documented or fixed; a confusing feature documented well is
  still confusing.
- Cannot measure whether anyone read it, absent analytics.
- Translation and localization are outside this skill; flag them rather than assuming.
- Cannot keep documentation true by itself; only ownership and review do that.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/types/doc-types.md` | Choosing or drafting a document | 850 |
| `references/maintenance/maintenance.md` | Setting up or auditing a docs set | 700 |

## Verification of Current Info

Last checked: 2026-12-03. No external standard is asserted; the four-type model is presented as a
working framework with its rationale. Document templates are this repository's conventions, not a claim
about industry practice.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. The four-type model is presented as a working framework; templates are this repository's conventions, not a claim about industry practice.

## Interaction with Other Skills

- **standards/documentation.md:** supplies prose rules; this skill supplies structure.
- **branding:** supplies voice for anything user-facing.
- **backend:** supplies the API semantics a reference documents.
- **devops:** supplies runbook procedures.
- **research-verification:** supplies citations for external claims.
- **procedure-engineering:** a documentation deliverable is still a task with acceptance criteria.

## Precedence

Default: **fourth**, below user instruction, procedure engineering, and the active engineering skill. A framework's own documentation convention overrides this skill's structure for that project.

