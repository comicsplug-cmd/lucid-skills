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

| domain | components | with a guide | no guide |
|---|---|---|---|
| `ai-engineering` | 12 | 6 | 6 |
| `analytics` | 8 | 5 | 3 |
| `android` | 12 | 6 | 6 |
| `architecture` | 10 | 6 | 4 |
| `backend` | 13 | 9 | 4 |
| `code-review` | 7 | 5 | 2 |
| `copywriting` | 9 | 5 | 4 |
| `current-affairs` | 5 | 5 | 0 |
| `database` | 11 | 6 | 5 |
| `devops` | 9 | 5 | 4 |
| `language` | 11 | 9 | 2 |
| `marketing` | 8 | 5 | 3 |
| `paid-ads` | 8 | 5 | 3 |
| `product-management` | 9 | 6 | 3 |
| `qa-testing` | 9 | 5 | 4 |
| `security` | 11 | 6 | 5 |
| `seo` | 9 | 5 | 4 |
| `technical-documentation` | 8 | 5 | 3 |
| `technical-research` | 7 | 5 | 2 |
| `ui` | 10 | 6 | 4 |
| `ux` | 8 | 5 | 3 |
| `web` | 17 | 5 | 12 |

Every domain declares its territory in `components.tsv`. A component with no guide is a part of
the domain where the model has no standard, so the guide count follows from the decomposition rather
than from a target — `lucid components` prints which components are still empty.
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
    components.tsv      the domain's territory — id, covers, boundary
    sources.tsv         source registry — id, url, title, status, accessed, note
    edges.tsv           how the guides relate — from, to, kind
    guides/
      idempotency.md    400-700 tokens, loaded one at a time
      ...
  security/  web/  database/  devops/  ...
standards/              cited by guides, read on demand
tools/lucid/            index, search, symptoms, retrieve, domains, capabilities,
                        components, list, check, stale
tools/route.py          checks the router index against the install
index/lucid.db          durable store, updated incrementally
```

## A domain is a grouping, and its components are the grouping written down

A domain is the skill. It is a **broad skill of skills** in the sense that it groups a territory, but
the grouping holds no content itself — the content is the guides.

A **component** is a part of that territory. It is a filing cabinet *inside* the skill: it cannot be
loaded, triggered, or installed, and the classifier never routes to one. Its only job is to say what
the domain covers, so that "is this domain complete?" is a query instead of an opinion.

`components.tsv` is one row per component:

```
id            covers                                                boundary
idempotency   safe retry, idempotency keys, duplicate suppression    transaction isolation is database
```

`boundary` is the column that keeps 22 decompositions from colliding — it names where the component
stops and which domain owns the rest, and the neighbouring domain declares the same edge back.

Every guide names one component, and every component needs at least one guide, because the guide is
what defines a good outcome for that part of the domain. A component with no guide is a part of the
domain where the model has no standard and will improvise — so the count of guides a domain should
have is not a number anybody picks. It is the number of components it covers.

```sh
lucid components              # every domain: declared, covered, empty, and which are empty
lucid components web          # one domain: per component, guides and sources
lucid search "focus trap" -d web -c accessibility
```

`--component` is a filter, not a route. It narrows the haystack inside a skill that is already
loaded, so nothing in it can send the model outside the domain it chose.

## Storage

Two layers, and they are not interchangeable:

| layer | what | why |
|---|---|---|
| durable | markdown, `components.tsv`, `sources.tsv`, `edges.tsv` | diffable, reviewable, mergeable, recoverable |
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
lucid search "focus trap" -d web -c accessibility
lucid symptoms "it charged my customer twice"
lucid retrieve backend/idempotency
lucid retrieve backend/idempotency#conflicts
lucid list backend
lucid export backend > corpus.tsv
lucid components            # declared territory vs guides written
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
component: idempotency
domain: backend
summary: Make a creating request safe to retry without duplicate side effects.
load_when: A POST or PATCH can be retried by a client, proxy, or queue — "it charged my customer twice".
bends_when: the side effect is not observable — a retry then looks identical to a first attempt.
sources: [idem-draft, rfc9457]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## What good looks like
## How to
## Worked example
## Variations
## Where this bends
## Signals you got it wrong
```

- **`## Variations` is for alternatives**, not for exceptions. A variant is another way to get the
  outcome the guide wants; it still sits inside the guide's frame. It keeps the `Not applicable:` line
  that stops a guide becoming a funnel.
- **`## Where this bends` is for the exception**, and it is a different claim: here the guide, or the
  standard behind it, is *wrong* — either because its hidden precondition is missing, or because
  practice does not match what the document says. A bend is written `Assumes X. Without X: Y.` and it
  must name, in backticks, a source already in the guide's `sources`; a bend with no practitioner
  behind it is a hunch, and `lucid check` rejects it. The section is **required**, on the same footing
  as `## How to` and `## Variations` — a guide that never says where it stops being true is read as
  unconditional, which is the failure this section exists to prevent.
- **`bends_when` is the one-line version** — third person, specific, the thing a router reads before
  loading the guide. It is the sibling of `load_when`: one says when to read this, the other says when
  to stop trusting it. `lucid check` warns while a guide has none, and the
  **Guide with no bend** view in the vault lists what is left.
- **Decay is not a bend.** A claim that was true and went stale is `recheck_by` and
  `current-affairs/drift`. A claim that is current and still false for your case is a bend. Both are
  real; they need different mechanisms.
- **`component`** must be one of the ids in the domain's `components.tsv`. A guide that fits none of
  them means the territory is incomplete — add the component rather than filing the guide somewhere
  it does not belong.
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
