# Lucid Skills

How-to guidance and standards for software and marketing work, built so a model can find the one thing
it needs and read nothing else.

## The principle

**Every line is a fact, a technique, or an example. No line is a prohibition, a precondition, or a
process step.**

The one exception is instructions about *reaching* knowledge — "search first" — because those cost one
call and return more than they cost. Guidance that narrows what you may produce is not guidance; it is
a rulebook, and a model reading a rulebook spends its effort on compliance instead of on the work.

`lucid check` enforces this mechanically. It fails on missing frontmatter, missing sources, or a guide
over budget, and it warns on imperative prohibitions outside quoted material.

## Domains

| domain | guides | covers |
|---|---|---|
| `backend` | 9 | resources, status codes, errors, pagination, idempotency, versioning, resilience, async delivery, observability |
| `security` | 6 | threat modelling, authentication, authorization, secrets, input validation, dependency risk |
| `web` | 5 | rendering strategy, hydration, state and data, accessibility, performance |
| `database` | 6 | schema design, indexing, query plans, transactions, migrations, N+1 |
| `devops` | 5 | pipelines, containers, rollout, config, incident response |
| `ai-engineering` | 6 | context budget, structured output, tool design, retrieval, evaluation, agent safety |
| `architecture` | 6 | boundaries, contracts, data ownership, ADR, diagrams, evolution |
| `code-review` | 5 | what to look for, size, reading a diff, feedback, the author's side |
| `qa-testing` | 5 | strategy, unit tests, doubles, integration, flaky tests |
| `technical-documentation` | 5 | forms, style, reference, structure, maintenance |

Ten domains built. The remaining ones from v1 (`android`, `technical-research`,
`product-management`, `language`, `current-affairs`, `ui`, `ux`, and the
twelve-domain marketing family) are rebuilt to this format one at a time, ordered by how fast their
sources drift.

`chief-of-staff` is not rebuilt as a domain. In v1 it was orchestration — a router that read the request
and forwarded to another skill — and it carried no knowledge. What it was trying to do is now done once,
at the package level, by `skills/classifier`.

## Two skills: a router and the corpus

This package installs **two** skills, and they do different jobs:

| Skill | Job | Cost |
|---|---|---|
| `classifier` | reads the request and names the one skill that should handle it | 91t description, 520t body |
| `lucid` | the corpus — how-to guides and standards across the domains | 126t description |

The router is separate on purpose. Its duty is routing; it holds no domain knowledge and it is not part of
the corpus. The corpus does not know what else is installed, and should not have to.

### Why a router at all

The harness matches a request against skill descriptions — but it does that by loading **all** of them.
With 30 installed domains that is 30 descriptions in every conversation, including the ones that touch none
of them: ~2,100t of description, ~900-1,000t after the harness truncates. The engine is fine; it is paying
to read a menu on every turn.

So one page is always in context, and it says where work goes:

```
classifier   91t description + 520t body, always available
   └── lucid   → lucid search / retrieve → one section, ~130t
   └── modern-web-guidance, deep-research, browser-use, ... (17 others)
```

The first draft of this file argued against a classifier, on the grounds that the harness already matches
descriptions so a router duplicates it for the price of a round trip. That reasoning was about routing
*accuracy*. The problem is cost: matching happens by loading the menu. A router replaces the menu with one
line.

### What the router must not be

A page of prose telling the model to "activate the relevant skill". That has no way to know what is
installed, so it drifts — and a router that names a skill which no longer exists sends work nowhere
without raising an error.

So the table is checked against the install:

```sh
python3 tools/route.py            # exit 1 if the table and the install disagree
python3 tools/route.py --table    # draft rows from what is actually installed
```

It fails on a skill named in the table but not installed (`stale`), and on one installed but missing from
the table (`unrouted`). Both are silent failures otherwise.

Inside the corpus, routing is a command rather than a paragraph:

```sh
lucid domains                       # domain, guides, scope — generated, so it cannot drift
lucid search "canary abort signal"  # already spans every domain
lucid retrieve domain/devops        # the brief, when the question is domain-level
```

Domain briefs are indexed so `lucid retrieve domain/<name>` resolves, but they are **excluded from search
results**. A brief names every topic in its domain, so it matches every query and answers none; it is a
destination reached by routing, not a ranking candidate. There is a test for that.

## Layout

```
skills/
  classifier/
    SKILL.md            the router — always available, no domain knowledge
  lucid/
    SKILL.md            the corpus entry point — search, then read one section
    domains/
      backend/
        BRIEF.md        scope + what has drifted; retrieved by id, never ranked
        sources.tsv     source registry — id, url, title, status, accessed, note
        edges.tsv       how the guides relate — from, to, kind
        guides/
          idempotency.md    400-700 tokens, loaded one at a time
          ...
    standards/          cited by guides, read on demand
    tools/lucid/        index, search, retrieve, domains, list, export, check, stale
    index/lucid.db      durable store, updated incrementally
tools/route.py          checks the router table against the install
```

## Storage

Two layers, and they are not interchangeable:

| layer | what | why |
|---|---|---|
| durable | markdown, `sources.tsv`, `edges.tsv` | diffable, reviewable, mergeable, recoverable |
| query | `skills/lucid/index/lucid.db` | BM25 over section-level chunks, sub-millisecond |

The database is **durable, not disposable**. `lucid index` updates it in place — rows are replaced and
rows whose file disappeared are swept. It is never dropped and rebuilt, because provenance would be
lost with it. The only deletion is the orphan sweep, which removes index rows, not content.

**Structured data is TSV, not JSON.** Repeated keys are tokens a model pays for and does not need:
one source row is ~18 tokens as TSV against ~44 as JSON. The same applies to every `lucid` output —
a 5-hit search is 127 tokens as TSV against 208 as JSON, a 39% saving on a call that runs every task.

`lucid export` flattens the whole corpus into one TSV. That is the machine-readable artifact: a single
file a model can read directly, and that git still diffs line by line.

## Use it

```sh
lucid index                 # update the index (incremental)
lucid search "idempotent create"
lucid retrieve backend/idempotency
lucid retrieve backend/idempotency#conflicts
lucid list backend
lucid export backend > corpus.tsv
lucid check                 # lint the corpus
lucid stale                 # past recheck_by
```

`search` returns TSV — id, measured token count, summary — so a model can choose before paying to
retrieve. `retrieve` with a `#section` returns only that section.

Standard library only. No network, no models, no API keys, no vector store. BM25 over a corpus this
size is stronger than embeddings and cannot go stale.

## Writing a guide

```markdown
---
id: idempotency
domain: backend
summary: Make a creating request safe to retry without duplicate side effects.
load_when: A POST or PATCH can be retried by a client, proxy, or queue.
sources: [idem-draft, rfc9457]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like
## How to
## Worked example
## Variations
## Signals you got it wrong
```

- **`## Variations` is mandatory.** It says where the guide's own advice stops applying, including a
  `Not applicable:` line. This is what keeps a guide from becoming a funnel.
- **`## Signals you got it wrong`** is diagnosis — symptom, cause, fix — rather than a list of bans.
- **`sources`** must resolve in the domain's `sources.tsv`. No source, no guide.
- **`recheck_by`** is 90 days for fast-moving domains (ads platforms, Android, analytics, OpenTelemetry)
  and 12 months for stable ones (RFCs, WCAG). `lucid stale` lists what is overdue.

### Sourcing rules

Standards are **cited, never rewritten** — link RFC 9457 rather than paraphrasing it. How-to is written
and sourced. Every source carries a `status`:

| status | meaning |
|---|---|
| `rfc` | published IETF standard |
| `standard` | other normative body — W3C, NIST, OWASP, ISO |
| `draft` | working document — cite as work in progress, never as a standard |
| `vendor` | first-party documentation for a product or spec |
| `practitioner` | named, dated, reputable practice writing |
| `opinion` | judgment with no external authority — label it |

The `status` field exists because the difference between "an RFC says" and "a draft says" is the
difference between a contract and a proposal. A guide that blurs them is confidently wrong.

## What this is not

No orchestrator. No manifests. No delegation briefs. No `refuses` maps. No precedence ladder.

What is still rejected is a router that carries no knowledge and no measurement — a page of prose telling
the model to "activate the relevant skill". It cannot know what is installed, so it drifts, and a router
naming a skill that no longer exists sends work nowhere without raising an error. `tools/route.py` is the
answer to that: the table is checked against the install, not maintained by hand.

Boundaries between domains are expressed as a pointer:

```markdown
## Not covered here
- Schema, indexes, transactions → `lucid search "schema and indexing"`
```

Three lines that point, rather than four keys that block.
