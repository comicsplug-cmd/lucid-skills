# Usage Examples

Six compositions, each doubling as an integration test case. Activation is **explicit**: the user names
the skills, or the request matches a `description` closely enough that the skill fires.

Skills are named by **id** below (`ui-design`); the display name is what a user says ("UI Design"). Both
resolve to the same skill — the id is the directory, the display name is the title.

Each case states what loads, in what order, what must be produced, and how to tell it worked. These are
the acceptance criteria for multi-skill activation — `aiskill validate` checks that every skill named
here exists, and every file path referenced resolves.

---

## 1. Add a settings page to an existing app

> "Use `product-management`, `ux-design`, and `ui-design` to add an accessible settings page."

| Order | Skill | Why this order |
|---|---|---|
| 1 | `product-management` | Which settings exist, and which are deliberately not built |
| 2 | `ux-design` | Grouping, navigation, states, error handling |
| 3 | `ui-design` | Layout, hierarchy, component states, contrast |

**Artifacts**

- A scope note: settings in, settings out, and why.
- A flow: entry points, save behaviour, destructive-action confirmation.
- A page spec: regions, hierarchy, component states, breakpoints, focus order.

**Proof it worked**

- Every destructive action has an undo or a confirmation, and the spec says which.
- Contrast passes on every text/background pair, including disabled states.
- The spec names behaviour at 320px and at 200% zoom.

**Boundary under test:** `product-management` owns scope and success; `ux-design` owns the flow;
`ui-design` owns the visual system. None of them writes the other's artifact.

---

## 2. Fix a slow endpoint

> "Use `database-engineering` and `backend-engineering`. This endpoint takes 4 seconds."

| Order | Skill | Why |
|---|---|---|
| 1 | `database-engineering` | Read the query plan before changing application code |
| 2 | `backend-engineering` | Serialisation, N+1, caching policy, contract impact |

**Artifacts**

- The query plan, before and after, with the command that produced it.
- The index or query change, and its write-path cost.
- The endpoint's measured latency, at the same load as the baseline.

**Proof it worked**

- A command result in this session shows p95 under the target.
- The change does not add an index that penalises the dominant write path.

**Boundary under test:** schema and indexes belong to `database-engineering`; the API contract and
caching semantics belong to `backend-engineering`.

---

## 3. Ship a service to production

> "Use `devops-engineering`, `cybersecurity-engineering`, and `qa-testing-engineering` to get this
> deployable."

| Order | Skill | Why |
|---|---|---|
| 1 | `cybersecurity-engineering` | Threat model and secret handling constrain the deployment |
| 2 | `devops-engineering` | Pipeline, image, rollout, rollback |
| 3 | `qa-testing-engineering` | What gates the rollout, and what evidence counts |

**Artifacts**

- A threat model with the deployment's trust boundaries.
- A pipeline definition, with a rollback path that has been executed at least once.
- A gate list: which tests block a deploy, and which only report.

**Proof it worked**

- The pipeline runs green from a clean checkout.
- Rollback is demonstrated, not described.
- No secret appears in the image, the repo, or the logs.

**Boundary under test:** security owns the requirement, devops owns the configuration, QA owns the gate.

---

## 4. Launch a product across paid, content, and social

> "Plan this: launch the new reconciliation feature to UK finance teams in Q1. Then delegate it."

| Order | Skill | Why |
|---|---|---|
| 1 | `chief-of-staff` | Scopes the work, writes `COS.md`, assigns owners |
| 2 | `market-research` | Competitor offers, buyer language, ad landscape |
| 3 | `marketing-strategy` | Audience, channel mix, budget, funnel, kill criteria |
| 4 | `brand-strategy` | Promise, proof hierarchy, voice for the launch |
| 5 | `advertising-copywriting` | Hooks, ad copy, landing page, script lines |
| 6 | `advertising-graphic-design` | Static set across placements |
| 7 | `paid-advertising` | Campaign structure, pacing, test design |
| 8 | `marketing-analytics` | Measurement plan, reconciliation, readout |

**Artifacts**

- `COS.md` with the task table, owners, and acceptance criteria.
- A plan with named audiences, channel jobs, budget split, and kill criteria.
- Creative variants with claim sources attached.
- A measurement plan whose events are verified as firing before launch.

**Proof it worked**

- Every claim in the creative has a source in the working document.
- The budget sums to the total, including production.
- The plan states what will be stopped if wave 1 misses its threshold.

**Boundary under test:** strategy sets direction, `paid-advertising` operates inside it, and
`marketing-analytics` owns the number that decides. `market-research` supplies evidence; it does not
recommend a plan.

---

## 5. Build an organic search programme

> "Use `seo-engineering` and `content-marketing`. We have 40 pages and no traffic."

| Order | Skill | Why |
|---|---|---|
| 1 | `seo-engineering` | Diagnose first: crawl, index, render, then relevance |
| 2 | `content-marketing` | Only then decide what to publish, update, or delete |
| 3 | `web-engineering` | Implements template, routing, and structured-data changes |

**Artifacts**

- A diagnosis classified as demand, relevance, technical, or authority — with evidence.
- A query map clustered by intent, with one page per intent.
- A content audit: keep, refresh, merge, or delete, with reasons.

**Proof it worked**

- The technical findings cite crawl output, not recollection.
- No two pages target the same intent.
- The audit includes deletions, not only additions.

**Boundary under test:** SEO owns the query and the page requirement; content owns whether the piece is
worth writing and how it reads; engineering owns the implementation.

---

## 6. An ad that spends and does not convert

> "Use `marketing-analytics` and `paid-advertising`. CPA doubled last week."

| Order | Skill | Why |
|---|---|---|
| 1 | `marketing-analytics` | Verify the event before optimising against it |
| 2 | `paid-advertising` | Then read delivery: audience, creative, bid, destination |

**Artifacts**

- A tracking check: event fires once, correct value, correct source, consent respected.
- A reconciliation: platform, analytics, CRM, with the gap explained.
- A diagnosis with one primary cause, and the change that follows.

**Proof it worked**

- The reported CPA is reconciled, not taken from the platform alone.
- The diagnosis distinguishes tracking from creative fatigue from saturation.
- Any causal claim is backed by a holdout or a spend step, or is labelled as a correlation.

**Boundary under test:** analytics owns the number and the model; paid owns the campaign. When they
disagree, both figures are reported with the gap, and the reconciled figure drives the decision.

---

## What these cases enforce

| Rule | Where it comes from |
|---|---|
| Explicit activation, smallest sufficient set | `chief-of-staff` selection protocol |
| One owner per seam | `refuses:` in each manifest |
| Evidence before a completion claim | `standards/definition-of-done.md` |
| No claim without substantiation | `standards/claims-and-disclosure.md` |
| Sources and dates for external facts | `standards/research.md` |

The full seam map is in `docs/skill-boundaries.md`; the machine-readable version is
`aiskill deps --json`.
