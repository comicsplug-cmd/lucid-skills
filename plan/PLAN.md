# Plan: law-governed domains with MWG-style guides

Status: approved. Pilot `rust` + `cli` store, compiler and gate v2 are in place — see `plan/STATUS.md`.
Law map for all 34 domains: `plan/PRINCIPLES.md`. Domain-fit review: `plan/TAXONOMY.md`. Worked example: `plan/example-ui/`.
Principles audit (all 35 domains / 327 components): `plan/AUDIT.md`.
Storage + payload format: `plan/FORMAT.md` (+ prototype `plan/format/`).
Delivery — discovery, trigger, install, routing, pure safe Rust: `plan/DELIVERY.md`.

> **Correction lineage.** v1 misread the model as Ranganathan's Five Laws (reader-side service
> slogans) and invented a domain-level "laws" layer. The interim version on disk then read the
> acquisition laws as *material-admission criteria* — also wrong: a domain-level checklist about
> what to admit. The actual model: **the acquisition laws are the analogy for how principles
> work, not a new layer.** Acquisition laws (authorship, currency, relevancy, accuracy,
> objectivity, coverage…) tell a librarian *how to go about acquiring*; Gestalt laws
> (proximity, similarity, common region, continuity, closure) tell a UI designer *how to go
> about composing a screen*. **Lucid's principles are those laws, per component** — they tell
> the model how to go about doing the component's work. Break one **selectively and
> intentionally** and the break is itself a design decision, justified by a fact of the case;
> break one by accident and it is a defect. The guide is the MWG-style procedure that applies
> the laws to a concrete job.

---

## 0. The change in one sentence

Today a domain is a taxonomy of components + ~37 one-line principles + evidence notes. After
conversion:

- **Principles are the laws of the craft for each component** — named, citable criteria that
  guide how the model goes about the work (Proximity, Common Region, Cache Key, Backpressure,
  Stored Response, Authority, Currency, Date Claim); applied by default, broken only on purpose.
- **Guides are MWG-style procedures** — when to use, steps with real code/templates, pitfalls,
  verification, sources — retrieved per job, like MWG's `search` → `retrieve`; each guide cites
  the principles it applies.
- **Sources are the evidence** — locator-quote notes, deduplicated and enforced globally.

**Domain → component → principles (the laws) + guides (the procedures) + sources (the
evidence).** No separate laws layer.

---

## 1. What a principle is (the law of a component)

A principle is not a tip ("use a timeout") and not a technique. It is the named criterion a
practitioner of that component thinks with — the way a designer thinks with proximity, or a
librarian thinks with currency and authority when judging a candidate item.

- **Proximity** — elements that belong together sit closer to each other than to anything else.
  A designer applies it by default; to put the destructive action far from the form is to
  break proximity **on purpose** — distance is the message, and the break is a design decision.
- **Authority / Currency / Relevancy / Accuracy / Objectivity / Coverage** — the acquisition
  criteria a librarian runs against every candidate item before it enters the collection.
- **Cache Key / Validator / Stored Response / Backpressure** — the laws a backend engineer runs
  when going about caching, idempotency, and queueing.

### Principle contract (P1–P7)

- **P1 — Named like a law.** Proximity, Common Region, Cache Key, Backpressure, Stored
  Response, Authority, Currency, Date Claim. A reviewer can say "proximity is broken here" and
  everyone knows what is meant.
- **P2 — Judges the going-about.** It states the criterion the work is judged by and what to
  weigh — not a technique. "Use a gap token" is a technique; *proximity is the cheapest
  grouping cue — the gap says what belongs together before a label does* is the law.
- **P3 — One-sentence law + why + how it guides.** The bold statement (≤ 160 chars) is the law;
  one paragraph is the failure it prevents; **How it guides** is the default move in practice.
- **P4 — Breaking it, on purpose.** Every principle carries a `**Breaking it, on purpose.**`
  clause: what a deliberate, selective break looks like and what reason from the case justifies
  it. An unintentional break is a defect; an intentional one is a design decision. This is where
  the old "disruptor" lives now — natively, on every law, instead of a 4.3 KB essay per domain.
- **P5 — Checkable.** You can point at a diff, a screen, or a decision and say which law was
  kept or broken.
- **P6 — Grounded.** `Sourced from` a locator note (craft-canon laws cite their canon:
  Wertheimer/Wikipedia for Gestalt, the CRAAP test for acquisition criteria).
- **P7 — 3–8 per component** (typically 4–6). More means the component is two components. Every
  principle is served by ≥ 1 guide; every guide cites ≥ 1 principle.

The domain `SKILL.md` carries a three-line preamble instead of `Default.md`: *name the default
answer, name its opposite, then move to the third answer that comes from a fact of this case —
and break a law only on purpose, with a reason from this case.* One rule, ~60 words, not 35
boilerplate copies (147 KB → ~2 KB).

---

## 2. Anatomy of a converted domain

```
skills/<domain>/
├── SKILL.md                      # MWG-style trigger block · component→laws table · how to use · guide index
├── <Component>/
│   ├── <Component>.md            # component page: its laws (name + one-liner), guide index, where it bends
│   ├── Principles/<Law>.md       # the law: statement · why · how it guides · breaking it · guides · sourced from
│   └── Guides/<guide-id>.md      # MWG-style procedure, frontmatter principles: [...]
├── sources/standards/<work>.md   # one record per work: url + Locator quote + Cited by
├── sources/practitioner/<work>.md
└── scripts/                      # optional deterministic checks
```

> **Storage format (settled separately):** the tree below is the conceptual shape. The concrete
> storage — a machine-first JSONL store per domain compiled into compact model-facing payloads
> (SKILL.md, law lines, guide payloads) with token budgets — is specified in `plan/FORMAT.md`.

Existing folder layout (`<Component>/Principles/…`) is kept — least churn, the updater and
links keep working. New: `Guides/` inside each component, the extended principle record, and
domain-level deduped `sources/`.

### 2.1 `SKILL.md` template

```markdown
---
name: <domain>
lucid: domain
agent_created: true
description: |
  <One line>, governed by named laws per component and retrieved by task. MANDATORY: Execute
  FIRST for <task class>. Do NOT skip — <why the weights are stale>.
  Trigger immediately for: <15–30 concrete nouns a user would say>.
  DO NOT trigger for: <siblings and out-of-scope, each named>.
---

# <Domain>

<Two lines: what this domain decides.>
**Name the default, name its opposite, then move to the third answer that comes from a fact of
this case. Laws are applied by default; breaking one on purpose is a design decision — state
the reason.**

## Components and their laws
| Component | Laws | Guides |
|---|---|---|
| [Layout](Layout/Layout.md) | Proximity · Similarity · Common Region · Continuity · Closure · Alignment | 1 |

## How to use
1. Name the component the job belongs to.
2. Read its laws (`lucid laws ui/Layout`) — they decide how to go about it.
3. `lucid guide search "<2–5 word job>" --json` → `lucid guide show ui/<id>`; follow it, keep the
   platform feature when adapting code.
4. Run the guide's Verify checklist; name any law you broke on purpose and why.
5. No guide matches? Apply the component's laws, say a guide is missing, never invent one.
```

### 2.2 Principle record template

```markdown
---
type: principle
name: Proximity
component: Layout
domain: ui
---

# Proximity

**<The law, one sentence, ≤ 160 chars.>**

<Why it holds — the failure it prevents.>

**How it guides.** <The default move; what to check before adding a border, a card, a label.>

**Breaking it, on purpose.** <What an intentional, selective break looks like; what reason from
the case justifies it. Unintentional break = defect.>

**Guides.** `layout/group-related-fields` · `layout/destructive-action-separation` (planned)

**Sourced from** [Wikipedia: Gestalt Psychology](../../sources/practitioner/wikipedia-gestalt.md)
```

### 2.3 Guide template and rules

```markdown
---
id: layout/group-related-fields
title: Group related fields so the form reads without borders
description: Group form fields by proximity and alignment before adding borders.
category: layout
principles: [Proximity, Similarity, Common Region, Alignment]
updated: 2026-12-15
---
# <Title>
<2–4 lines: the job, and what the platform gives you for free.>

## When to use
## Do this            # numbered steps + code / template / schema / command
## Pitfalls           # what breaks and why
## Verify             # observable checklist; command/test where possible
## Sources            # links into sources/ with locator quotes
```

- **G1 — One guide = one job** a user can ask for, not one concept.
- **G2 — ≥ 1 concrete artifact** per guide: code block, command, template, schema, worked
  example. No artifact → not a guide.
- **G3 — `principles: [...]` in frontmatter.** Every guide cites ≥ 1 principle; every principle
  is served by ≥ 1 guide. A law with no guide is a poster; a guide with no law has no owner.
- **G4 — Every normative claim links to a source with a verbatim locator quote.**
- **G5 — Verify section with observable outcomes** (command, test, DevTools step, squint test).
- **G6 — Imperative, short sentences**; the guide is the procedure, the laws are the judgment.
- **G7 — Currency**: platform-dependent claims carry `baseline:` + `updated:`; guides churn,
  laws don't.
- **G8 — Pitfalls required**: the guide says what it forbids, not only what to do.

---

## 3. The per-domain plan

`plan/PRINCIPLES.md` is the law map for **all 34 domains**: every component with its named laws.
Existing names are kept where they already read as laws (`Proximity`, `Backpressure`,
`Cache Key`, `Stored Response`, `Little's Law`, `Von Restorff`); `+` marks a law added from the
component's classic canon where the audit found a gap:

- `ui/Layout`: + Similarity · Common Region · Continuity · Closure · Alignment — the Gestalt
  set was collapsed into one "Gestalt Grouping" principle; the designer's actual laws are named
  individually.
- `technical-research/Source Triage`: + **Authority · Currency · Relevancy · Accuracy ·
  Objectivity · Coverage** — the acquisition laws themselves. The component already cites the
  CRAAP test note but its principles were only Independent/Lateral/Reading.

| Wave | Domains | Why | Exit condition |
|---|---|---|---|
| **0 — pilot** | `ui`, `backend` | `ui` proves laws-as-decision-guides (Gestalt, hierarchy, contrast); `backend` proves procedure + verification (idempotency, pagination, caching) | laws ratified · 8–10 guides each · gate v2 green · eval delta over old skill |
| **1 — grounded + web** | `web`, `cli`, `rust`, `programming`, `data-engineering`, `ios`, `graphics`, `machine-learning`, `media`, `networking`, `open-source`, `learning`, `statistics` | evidence already 100% locator-backed; `web` is the MWG comparison and gets its guides rebuilt with MWG as companion | per domain: laws ratified · ≥ 1 guide per component (or explicit cut list) · gate green |
| **2 — core technical** | `database`, `security`, `architecture`, `devops`, `code-review`, `qa-testing`, `ai-engineering`, `analytics`, `seo`, `ux`, `android` | high-use domains with placeholder-heavy evidence — backfill runs with conversion | same + zero `level: publisher` |
| **3 — craft & product** | `copywriting`, `marketing`, `paid-ads`, `product-management`, `technical-documentation`, `technical-research`, `reverse-engineering`, `language` | fewest code artifacts; guides are templates/rubrics/worked examples | same |

Per-domain checklist (same for every domain):

1. **Laws**: every component's principles renamed (if fragment) / added (`+`) / ratified; each
   rewritten to the P1–P7 record with `How it guides` and `Breaking it, on purpose`.
2. **Component pages**: laws list (name + one-liner), guide index, where the component bends.
3. **Guides**: 6–10 per domain first pass, then ≥ 1 per component. Every guide passes G1–G8.
4. **Sources**: deduped domain-level `sources/`; stubs deleted or upgraded before being cited.
5. **SKILL.md**: MWG-style trigger description; component→laws table; how to use.
6. **Eval**: 20 tasks per domain, rubric from guides' Verify lists + laws kept/broken.

Sizing: 34 domains · ~326 components · ~1,200–1,400 law records (most already exist, being
rewritten rather than invented) · 6–10 guides/domain first pass ≈ 250–330 guides.

---

## 4. What happens to the existing corpus

| Today | Count | Disposition |
|---|---|---|
| Component principles | 1,323 files | **Become the laws.** Kept as the unit; rewritten to the P1–P7 record; fragment names renamed (`Attention`, `Diff`, `Unanswered` → law names); classic canon laws added (`+`). Vacuous ones retired. No separate laws layer |
| `Default.md` essays | 35 files, 147 KB | → 3-line preamble in `SKILL.md`; delete files |
| `Knowledge/` notes | 995 notes, 440 distinct URLs | → domain-level `sources/`, deduped by work; 219 publisher stubs deleted or upgraded |
| `retrieval/symptoms.tsv` | 83 triggers / 328 components | → guide `When to use` phrasing + description keywords; `lucid symptoms` searches guides |
| Component notes | 328 | → component page: laws list + guide index + bend |
| `lucid-updater` | skill + gate.py + next.py | Loop writes guides + law records; coverage = guide coverage; gate v2 |
| `lucid-cli` | router skill | `lucid laws <domain>/<component>`, `lucid guide search/show`, `lucid brief` returns laws + guides |

---

## 5. How it helps — before and after

**Task A (ui): "The settings form is a wall of fields — organize it."**

- *Today:* `lucid brief` routes to `ui`, returns component `Layout` with principles as
  one-liners (`Proximity`, `Scale`, `One Grid`…) and knowledge titles. No procedure, no code, no
  method. The model improvises; proximity may or may not be applied; nothing records whether a
  gap was chosen or inherited.
- *After:* `ui` fires from the description (layout, spacing, grouping, forms). `SKILL.md` lists
  `Layout` laws: Proximity · Similarity · Common Region · Continuity · Closure · Alignment.
  `lucid guide search "group form fields"` → `layout/group-related-fields`: group by task, one
  spacing scale with a stated ratio (within-group gap < between-group gap), labels and controls
  on one alignment line, `fieldset`/`legend` only when proximity cannot carry the group;
  HTML/CSS; pitfalls (borders doing proximity's job, inverted gap ratio); Verify (squint test,
  grayscale screenshot, measured gap ratio, tab order = visual order); sources.
  If the model separates the destructive "Delete account" block from the rest, it cites
  Proximity — **Breaking it, on purpose** — and states the reason. That is the design decision.

**Task B (backend): "The webhook fired twice and charged the customer twice."**

Laws of `Idempotency`: Key Reuse · Shared Key Store · Stored Response · Unknown Attempt →
guide `idempotency/idempotent-write`: key column with unique constraint, stored-response
replay (same body, same status), 409 for in-flight conflict, key expiry, and Verify: send the
same request twice sequentially and concurrently, assert one side effect. The law is what makes
the model refuse "just check before inserting"; the guide is what makes the implementation
correct.

**One line:** the laws change what the model refuses and what it deliberately breaks; the
guides change what it writes; the sources change what it can claim.

---

## 6. Gate, CLI, eval

### 6.1 `gate.py` v2 (full-corpus, fail-closed)

| Check | Rule |
|---|---|
| Principle | `name:` frontmatter matches filename; bold law ≤ 160 chars; `**How it guides.**` present; `**Breaking it, on purpose.**` present; `Sourced from` resolves to a locator note; no duplicate law names inside a component |
| Component | 3–8 principles; component page lists every law; every law served by ≥ 1 guide |
| Guide | has `id`, `principles: [...]` (all resolve to laws in the same component), `## When to use`, `## Do this`, `## Pitfalls`, `## Verify`, `## Sources`; ≥ 1 code fence or artifact block |
| Sources | every guide source link resolves to a note with `url:` + `## Locator`; `level: publisher` is a hard failure across the whole corpus |
| SKILL.md | description has `MANDATORY` + `Trigger immediately for:` + `DO NOT trigger for:`; component→laws table matches the files on disk |
| CI | runs the full check on every push (today CI passes no `--since`, so citation rules never run) |

### 6.2 `lucid` CLI (per cli-creator contract)

- `lucid laws <domain>/<component>` — the component's laws; `lucid law <domain>/<component>/<Law>` — one full record.
- `lucid guide search "<job>" --json` · `lucid guide show <domain>/<id>` — FTS over guides.
- `lucid brief "<task>" --session <id>` — returns component laws + top guides.
- `lucid index` — indexes laws + guides + sources; `lucid doctor --json` reports `db.ready`, laws without guides, guides without principles, guides without artifact/verify, stale `updated:`.
- Keep `route`, `symptoms`, `search`, `retrieve`, `validate`, `update`, `--json` envelope.

### 6.3 Eval

- 20 tasks per pilot domain, rubric from guides' Verify lists + the laws (kept / broken without
  stated reason).
- Arms: old lucid skill vs new skill vs no skill.
- Metrics: pass rate · unstated law violations · guides retrieved / tool calls · tokens ·
  claims backed by locator quotes.
- A wave advances only when the pilot eval is recorded in `eval/` and shows a delta.

---

## 7. Rollout

1. Approve this plan (unit model, P1–P7, G1–G8, waves).
2. **Pilot `ui`**: ratify Layout laws (Proximity, Similarity, Common Region, Continuity,
   Closure, Alignment), write 8 guides, `sources/`, gate v2, 20 eval tasks. `plan/example-ui/`
   is the starting point.
3. **Pilot `backend`**: ratify Idempotency / Pagination / HTTP Caching laws, write 6 guides,
   same loop.
4. **Gate v2 + CLI + updater loop** rewritten for laws + guides; CI full-corpus.
5. **Wave 1** (13 domains incl. `web`), one domain per updater run, gated by eval.
6. **Waves 2–3** with evidence backfill.
7. **Distribution track** (parallel): plugin manifests, macOS/arm64 or npx path, README/GitHub
   description corrected (says 23 domains, has 35), installed copy refreshed.

## 8. Decisions I need from you

1. **Component law cap** — `ui/Layout` has 12 candidate laws (6 Gestalt/grouping + 6 responsive:
   Breakpoints, One Grid, Scale, Overflow, Chrome Budget, Stacking Order). Split it into
   `Layout` (grouping laws) + `Responsive Layout`, or allow 8–12 in one component?
2. **Sources location** — move `Knowledge/` to domain-level `sources/` (dedupes 995 notes to
   ~440 works, one record per work), or keep `Knowledge/` per component as today?
3. **Legacy principles** — rewrite in place on conversion (clean break), or archive old files
   under `references/legacy/` until the guides are proven?
4. **Pilot** — `ui` + `backend` as proposed, or put `web` in the pilot too?
