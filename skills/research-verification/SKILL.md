---
id: research-verification
name: research-verification
display_name: Research/Verification
description: "Research method and fact verification. Use when a claim needs a source before it is stated, when two sources disagree, when checking whether a version, flag, API, or benchmark is current, when investigating an unfamiliar technology, or when a decision rests on an assertion about the world. Provides source triage, triangulation, version verification, and citation discipline — including when the honest answer is UNKNOWN."
version: 0.1.0
family: quality
platforms: [all]
depends_on: []
referenced_by: [procedure-engineering, technical-documentation, product-design]
token_budget: 2000
last_verified: 2026-12-03
update_status: active
sources: []
agent_created: true
---

# Research/Verification

## Purpose

Replace recall with evidence. The output is a claim with a source, a date, and a confidence level — or
the word UNKNOWN, which is a legitimate and required answer.

## When to Activate

- A technical claim is about to be stated as fact.
- A version, flag, endpoint, price, or benchmark matters to the decision.
- Two authoritative sources conflict.
- Investigating an unfamiliar technology before committing to it.
- Someone asks "is this still true?" or "is that the current way?".
- Preparing a document that makes external claims.

## When NOT to Activate

- Deciding what the product should do — that is `product-design`.
- Structuring the resulting document — that is `technical-documentation`.
- Implementing the finding — the relevant engineering skill.
- An opinion about code style or architecture with no external fact at stake.
- A question about the user's own system, which is answered by reading their code, not the internet.

## Scope

**Owns:** query design · source triage and hierarchy · triangulation · version and date verification ·
contradiction handling · citation format · the UNKNOWN discipline · confidence reporting.

**Defers to:** `technical-documentation` for document structure and prose · `product-design` for what a
finding means for scope · domain skills for what a finding means technically · `cybersecurity` for
whether an advisory applies to a given deployment.

## Areas of Expertise

- Decomposing a vague question into answerable sub-questions.
- Distinguishing primary artifacts (source code, spec, changelog) from commentary about them.
- Recognizing a documentation page that is stale relative to its own source.
- "Absence of evidence" versus "evidence of absence" — the most common research error.
- Version-scoped claims: a fact about 1.x is not a fact about 2.0.
- Reporting a conflict without resolving it in favor of the convenient side.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Source evaluation** — Tiers, independence, staleness signals
- **Fact-checking** — Decomposition, execution-first verification
- **Citation** — Inline format, access dates, version scoping
- **Verification methodology** — Triangulation, contradiction handling, confidence language

## Required Workflows

1. **Restate the claim as something falsifiable.** "X is faster" → "X has lower p95 latency than Y for
   workload Z, as measured by a benchmark that exists."
2. **Decompose into sub-questions** that can each be answered by one source.
3. **Choose sources by tier**, and prefer executing the artifact over reading about it. Detail:
   `references/sources/source-evaluation.md`.
4. **Verify by execution where possible.** `--help`, a version command, a probe request. A flag that
   appears in a blog post and not in `--help` does not exist.
5. **Triangulate**: at least two independent sources for anything consequential, and independence means
   they do not both derive from the same press release.
6. **Record contradictions rather than smoothing them.** Name both, and what would settle it.
7. **Cite inline with a date.** See `standards/research.md` §2 for the format.
8. **State confidence and the resolution path** for anything unresolved.

## Engineering Standards

1. **No technical claim without a source or a command result.** Recall is a hypothesis, not evidence
   (`standards/research.md` §5).
2. **Every version-specific claim names the version.** "Current" without a number is not a claim.
3. **Every web citation carries an access date.** Pages change; the citation must be reproducible as of
   a date.
4. **UNKNOWN is a valid answer and is preferred to a guess.** Record what would resolve it.
5. **"Not found" is not "does not exist".** Say which one you established.
6. **Quote exactly.** Paraphrasing a spec is how a requirement becomes an opinion.
7. **Tier 5 is never a citation.** Community answers and model recall are leads, not sources.
8. **Report the conflict.** Two credible sources disagreeing is a finding, not an inconvenience.

## Limitations

- Cannot access paywalled, authenticated, or offline sources; that is reported as a gap.
- Cannot establish facts about a private system without reading it.
- Cannot predict the future; roadmap documents are intent, not fact.
- Search results are ranked by relevance to a query, not by truth; a high rank is not a credential.
- Cannot verify a benchmark it did not run; published benchmarks are cited as claims, with their
  methodology noted.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/sources/source-evaluation.md` | Judging a source | 750 |
| `references/protocol/verification-protocol.md` | Running a verification | 800 |

## Verification of Current Info

Last checked: 2026-12-03. This skill makes no external factual claims of its own; it describes a method.
Its own source hierarchy is defined in `standards/research.md` and is deliberately stable.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. This skill makes no external factual claims of its own; its source hierarchy lives in the shared research standard and is deliberately stable.

## Interaction with Other Skills

- **procedure-engineering:** invokes this skill during Frame step 4 and whenever a claim needs support.
- **technical-documentation:** consumes verified claims; this skill supplies the citations.
- **product-design:** consumes findings about users, competitors, and markets.
- **cybersecurity:** asks this skill whether an advisory applies to a pinned version.
- **all engineering skills:** ask this skill instead of recalling an API signature.

## Precedence

Default: **fourth**, below user instruction, procedure engineering, and the active engineering skill. Where a skill asserts something from memory and a source contradicts it, the source wins and the conflict is reported.

