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
| `ui` | 6 | visual hierarchy, typography, colour, layout, components, design systems |
| `ux` | 5 | research, usability, information architecture, interaction design, journeys |
| `web` | 5 | rendering strategy, hydration, state and data, accessibility, performance |
| `copywriting` | 5 | headlines, hooks, calls to action, landing pages, email |
| `current-affairs` | 5 | sweep, drift, verification, proposals, acceptance |
| `database` | 6 | schema design, indexing, query plans, transactions, migrations, N+1 |
| `devops` | 5 | pipelines, containers, rollout, config, incident response |
| `ai-engineering` | 6 | context budget, structured output, tool design, retrieval, evaluation, agent safety |
| `analytics` | 5 | measurement plan, event tracking, attribution, reporting, data quality |
| `android` | 6 | state, recomposition, lifecycle, persistence, background work, platform target |
| `architecture` | 6 | boundaries, contracts, data ownership, ADR, diagrams, evolution |
| `code-review` | 5 | what to look for, size, reading a diff, feedback, the author's side |
| `language` | 5 | register, precision, voice, evaluation, patterns |
| `marketing` | 5 | positioning, messaging, segmentation, campaign, brand |
| `product-management` | 6 | problem framing, prioritisation, appetite, discovery, specs, outcomes |
| `paid-ads` | 5 | structure, targeting, bidding, creative testing, budget pacing |
| `qa-testing` | 5 | strategy, unit tests, doubles, integration, flaky tests |
| `seo` | 5 | intent, on-page, technical, keyword clusters, content |
| `technical-documentation` | 5 | forms, style, reference, structure, maintenance |
| `technical-research` | 5 | source triage, triangulation, version check, citation, uncertainty |

All twenty-two domains are built. `chief-of-staff` became the classifier, and the twelve v1 marketing
skills became five. Nothing remains on the rebuild list.

`chief-of-staff` is not rebuilt as a domain. In v1 it was orchestration — a router that read the request
and forwarded to another skill — and it carried no knowledge. What it was trying to do is now done once,
at the package level, by `skills/classifier`.

v1's `language-engineering` covered choosing a programming language and toolchains. This `language`
domain follows the writing-quality brief instead — register, precision, voice, evaluation, patterns —
which is what the target structure specified. The engineering half is already distributed across the
engineering domains, so carrying it here would duplicate it.

The marketing family is rebuilt as **five** domains — `marketing`, `copywriting`, `seo`, `paid-ads`,
`analytics` — not the twelve v1 shipped. v1's split followed team boundaries rather than knowledge:
`marketing-strategy`, `brand-strategy`, `content-marketing` and `market-research` all answer "what should
we say and to whom", and a reader who lands in the wrong one of the four gets a partial answer. The same
applies to `advertising-graphic-design`, `motion-graphics` and `video-advertising`, which are one craft
with three output formats. Five skills that each cover their subject beat twelve that each cover a
quarter of it, and the router only has to be right once.

## One router, one skill per domain

Every domain is its own skill, installed separately and loadable on its own. The router is a
separate skill with a separate duty: it holds an index of what each skill and each domain can do,
and names the one that fits the request.

| Skill | Job | Holds |
|---|---|---|
| `classifier` | read the request, name the skill, stop | an index of capabilities — no knowledge |
| `backend`, `security`, `web`, ... | one per domain | that domain's guides, sources, edges |

The router does not bundle the domains and is not part of any of them. Its only content is the
capability index and the routing rules.

### The index is generated

A hand-written router drifts: it names skills that were removed, and omits ones that were added.
Both fail silently — work goes nowhere, and nothing raises an error. So the index comes from the
corpus:

```sh
lucid capabilities    # markdown rows: | domain | capability, capability, ... |
lucid domains         # same data as TSV, with guide counts
python3 tools/route.py   # exit 1 if the index and the install disagree
```

`tools/route.py` checks both directions — a skill named but not installed (`stale`), and one
installed but missing from the index (`unrouted`). A test also asserts that a domain's capability
count equals its guide count, so the index cannot quietly under-describe a domain.

### Inside a domain

```sh
lucid search "canary abort signal" --domain devops
lucid retrieve devops/rollout#how-to
```

A section, not a guide. Domain `SKILL.md` files carry the trigger and the three-step workflow and
no knowledge; the knowledge is in `guides/`.

### Before the mechanism has a name

Most requests arrive from someone who wants a result and does not build software. "It charged my
customer twice" is a complete description of what they want fixed, and it contains none of this
corpus's vocabulary — so a search for its words finds nothing.

```sh
lucid symptoms "it charged my customer twice"
```

`symptoms` matches **only** `load_when`, the one curated sentence per guide that says when the guide
applies. That makes it precise: a term that hits a trigger has already been judged relevant by
whoever wrote the guide, whereas a term that hits a body has not. Guide-level rows only, so one
guide is one line.

It is a fast path, not a translator. On phrasing the corpus has not seen it reaches the right guide
about 40% of the time and gets it into the top three about 60% — useful, and not enough on its own.
The rest of the work is `skills/classifier/SYMPTOMS.md`: a table of what arrives against the word to
search, so the model restates the symptom as a mechanism and searches that. A mechanism search is
what the 130-query retrieval suite measures, and it is near-total.

## Layout

```
skills/
  classifier/
    SKILL.md            the router — capability index + rules, no knowledge
    SYMPTOMS.md         what arrives → the word to search, read on demand
  backend/              one skill per domain
    SKILL.md            trigger + search/retrieve/verify; no knowledge
    sources.tsv         source registry — id, url, title, status, accessed, note
    edges.tsv           how the guides relate — from, to, kind
    guides/
      idempotency.md    400-700 tokens, loaded one at a time
      ...
  security/  web/  database/  devops/  ...
standards/              cited by guides, read on demand
tools/lucid/            index, search, retrieve, domains, capabilities, list, check, stale
tools/route.py          checks the router index against the install
index/lucid.db          durable store, updated incrementally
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
lucid symptoms "it charged my customer twice"
lucid retrieve backend/idempotency
lucid retrieve backend/idempotency#conflicts
lucid list backend
lucid export backend > corpus.tsv
lucid check                 # lint the corpus
lucid stale                 # past recheck_by
```

`search` returns TSV — id, measured token count, summary — so a model can choose before paying to
retrieve. `retrieve` with a `#section` returns only that section. `symptoms` returns id and trigger.

Standard library only. No network, no models, no API keys, no vector store. BM25 over a corpus this
size is stronger than embeddings and cannot go stale.

## Writing a guide

```markdown
---
id: idempotency
domain: backend
summary: Make a creating request safe to retry without duplicate side effects.
load_when: A POST or PATCH can be retried by a client, proxy, or queue — "it charged my customer twice".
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
- **`load_when` carries two registers.** The condition in this corpus's vocabulary, then the words a
  person would actually use, in quotes. The first is what a reader who knows the mechanism
  recognises; the second is the only thing a reader who does not can match on. `lucid check` requires
  the quoted half, because a trigger without it is reachable only by someone who already knew the
  answer. A test asserts every trigger retrieves its own guide.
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
