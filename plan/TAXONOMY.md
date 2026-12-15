# TAXONOMY: are the 35 domains fit to be domains?

Review of every domain against one question: **is this a craft of its own, or a facet of another
craft wearing a domain's name?** Applied to `PRINCIPLES.md`; the accepted moves are already
applied there.

---

## 0. Verdict

**33 of 35 stand as domains. One merges away, two components move, one duplicate is deduped.**

| Change | From | To | Result |
|---|---|---|---|
| **Merge** | `current-affairs` (6 comps, 18 laws) | `technical-research` (7 → 12 comps) | −1 domain |
| **Move** | `language/Prompt Structure` (5 laws) | `ai-engineering` (13 → 14 comps) | language 12 → 11 |
| **Merge components** | `marketing/Pricing` (4) + `product-management/Pricing Packaging` (4) | one `Pricing & Packaging` (8 laws) in `product-management` | marketing 9 → 8 |
| **Dedupe** | `analytics/Consent` ↔ `web/Privacy` (Consent Version, Withdrawal duplicated) | one law per name, boundary stated | 0 comps lost |

**After: 34 domains · 326 components · 1,278 laws — every component 3–8 laws.**

Why the bar is not "too many domains": cross-domain duplication is tiny. Across 35 domains
only **11 principle names** are shared, and most are homonyms (`Deadline` backend/web,
`Thresholds` android/web, `Container` copywriting/paid-ads, `Composition` programming/ui,
`Evidence` product-management/ux). Component-name homonyms (`Errors` backend/rust,
`Containers` devops/media, `Pipelines` devops/media, `State` android/ios, `Evaluation`
ai-engineering/language) are resolved by domain-scoped ids. The domains are not overlapping in
substance — the few real overlaps are listed in §4.

---

## 1. The test used

- **D1 — distinct craft.** A named practitioner discipline with its own canon and its own class
  of decision. "Would a practitioner of X call themselves something other than a practitioner
  of Y?"
- **D2 — owns its laws.** Its laws are not another domain's laws reapplied (shared-name check).
- **D3 — mass.** ≥ 5 components and ≥ 15 laws. Below that it is a component, not a domain.
  (All 35 pass: smallest are 6 comps / 18 laws.)
- **D4 — own trigger vocabulary.** A request routes here and not to a sibling.
- **D5 — facet test (the user's question).** If its components read as facets of another
  domain's craft *and* that domain has room (≤ ~17 comps), it is a component there. A domain
  that cannot fit the 3–8 law cap as one component needs ≥ 2 components — which means it is
  a domain (or nothing).

---

## 2. Verdicts — all 35 domains

| Domain | Comp | Laws | Verdict | Why |
|---|---|---|---|---|
| ai-engineering | 14 | 58 | **KEEP** (+Prompt Structure) | LLM-systems craft: agents, RAG, evals, context, prompts. Distinct from ML (model training) and statistics. |
| analytics | 8 | 41 | **KEEP** | Measurement craft: events, attribution, reporting. Statistics owns the math, analytics owns the instrument. |
| android | 14 | 71 | **KEEP** | Platform craft with its own lifecycle/permissions/recomposition canon. |
| architecture | 11 | 59 | **KEEP** | System-design craft: boundaries, ownership, consistency, evolution. |
| backend | 14 | 58 | **KEEP** | Server-side craft: contracts, idempotency, pagination, caching. |
| cli | 7 | 21 | **KEEP** (borderline) | Small but own canon (exit codes, streams, help, automation). Cannot be one component (21 laws > cap); would push `programming` to 17 comps. |
| code-review | 7 | 23 | **KEEP** (borderline) | Reviewer's craft: read order, risk, size, feedback, approval. Folding into `programming` gives it 17 comps and mixes process with craft. |
| copywriting | 10 | 41 | **KEEP** | Words that persuade: headlines, hooks, CTA, microcopy, offers. Marketing is strategy, copy is the craft. |
| database | 13 | 66 | **KEEP** | Storage/query craft: schema, plans, migrations, transactions, replication. |
| devops | 9 | 47 | **KEEP** | Operations craft: rollout, IaC, incidents, monitoring, cost. |
| graphics | 7 | 23 | **KEEP** | GPU/rendering craft: pipeline, shaders, textures, render loop. Only WebGL is browser-specific. |
| ios | 7 | 22 | **KEEP** | Platform craft distinct from android (SwiftUI/Swift vs Compose/Kotlin). Thin, but a real craft. |
| language | 11 | 57 | **KEEP** (Prompt Structure moved out) | Sentence-level writing craft: precision, ambiguity, register, voice, translation, normative words, instructions. Boundary with technical-documentation (§4). |
| learning | 7 | 21 | **KEEP** | Instructional-design science: retrieval, spacing, interleaving, dual coding, feedback. |
| machine-learning | 7 | 23 | **KEEP** | Model-training craft: data, splits, overfitting, regularization, drift. Distinct from ai-engineering (LLM systems). |
| marketing | 8 | 32 | **KEEP** (−Pricing) | Go-to-market strategy: positioning, segmentation, channels, messaging, brand. |
| media | 7 | 22 | **KEEP** | Codecs, containers, streams, sync, timing — multimedia engineering, not graphics. |
| networking | 7 | 22 | **KEEP** | Protocol/latency craft: DNS, HTTP, connections, CDNs, load balancing. |
| open-source | 7 | 23 | **KEEP** | Maintainer craft: licensing, governance, triage, releases, sustainability. Not devops. |
| paid-ads | 8 | 32 | **KEEP** | Media-buying craft: auction, budget, feeds, retargeting, conversion measurement. Own practitioner, own platform mechanics. |
| product-management | 9 | 38 | **KEEP** (+Pricing & Packaging) | Product-decision craft: problem framing, specs, prioritisation, outcomes. |
| programming | 10 | 39 | **KEEP** | Language-agnostic code craft: abstraction, naming, state, types, refactoring. |
| qa-testing | 11 | 35 | **KEEP** | Testing craft: strategy, doubles, flaky, e2e, test data. |
| reverse-engineering | 9 | 21 | **KEEP** (borderline) | Investigation method: framing, decomposition, evidence, coverage, cross-checking. Not a facet of research (§3). |
| rust | 7 | 22 | **KEEP** | Language craft: ownership, borrowing, lifetimes, traits, errors, concurrency. Platform-specific like ios/android. |
| security | 12 | 62 | **KEEP** | Security craft: authn/authz, input/output, secrets, crypto, sessions, threat modelling. |
| seo | 11 | 44 | **KEEP** | Search-visibility craft: intent, technical, structured data, site moves, AI visibility. |
| statistics | 7 | 23 | **KEEP** | Inference craft: sampling, distributions, experiments, causation, regression. Foundational for analytics and ML. |
| technical-documentation | 8 | 33 | **KEEP** | Docs-product craft: tutorials, reference, release notes, docs testing, maintenance. |
| technical-research | 12 | 52 | **KEEP** (+current-affairs) | Research & verification craft: sourcing, citation, triangulation, uncertainty, version checks, acceptance/sweep of claims. |
| ui | 13 | 68 | **KEEP** | Visual-design craft: hierarchy, colour, type, spacing, motion, components, theming. |
| ux | 9 | 43 | **KEEP** | Flows & research craft: IA, journeys, usability, prototyping, content design. |
| web | 17 | 69 | **KEEP** | Browser-platform craft: semantics, forms, routing, hydration, storage, performance, client security. |
| ~~current-affairs~~ | 6 | 18 | **MERGE → technical-research** | See §3. |

---

## 3. The changes, in detail

### 3.1 `current-affairs` → merged into `technical-research` (domain −1)

**Why it is not a domain.** Its six components (Acceptance, Consistency, Drift, Proposal, Sweep,
Verify) are a *workflow for keeping a record of changing claims* — accept/reject a change, detect
drift, sweep sources, propose corrections. That is a use-case built from research-verification
laws, not a craft with its own canon; 17% sourced; the laws are already the research domain's
(verify, date, recheck). `technical-research` owns sourcing, citation, triangulation,
uncertainty and version checks — the same decision class.

**Mapping (applied to PRINCIPLES.md):**

| current-affairs | Becomes |
|---|---|
| Verify (Primary Source · Quoted Claim · HARKing Guard · Lead Verification) | new component **`Verify`** in technical-research (4 laws) |
| Drift (Claim Version · Recheck Date · Version Drift) | folded into **`Version Check`** (now Behaviour · Current · Facts · Claim Version · Recheck Date) |
| Acceptance (Ownership · Owner Wrote · Rejection Path) | new component **`Acceptance`** (3) |
| Consistency (Declared API · Zero Promises Instability) | new component **`Consistency`** (3, + `Stability Promise`) |
| Proposal (Checker · Correction · Proposal Rule) | new component **`Proposal`** (3) |
| Sweep (Manual Sweep · Unchanged Check · Sweep Date) | new component **`Sweep`** (3) |

`technical-research`: 7 → 12 components. Its `Source Triage` now holds the 6 acquisition
criteria + Reading; `Independent` and `Lateral` moved to `Triangulation` (5 laws) so no
component exceeds the cap.

### 3.2 `language/Prompt Structure` → moved to `ai-engineering`

**Why.** Its five laws are about LLM prompts specifically (Checkable · Contract · Delimiters ·
Example · Position: "a prompt is a contract only while its shape is stable"). `ai-engineering`
had no prompt component — the most conspicuous hole in the domain (13 components, none about
prompting). `language` keeps the sentence-level craft (11 components: Ambiguity, Document
Structure, Evaluation, Instruction English, Normative Words, Patterns, Plain Language,
Precision, Register, Translation, Voice). `Instruction English` stays in language: it is about
writing instructions people follow (verbs, branches, working memory), not model prompts.

### 3.3 Pricing merged — `marketing/Pricing` + `product-management/Pricing Packaging` → one component

**Evidence it was one craft split in two:** the same law written twice —
*"Tiers are choices about who they are for"* (marketing) vs *"A tier describes a customer, not a
feature count"* (product-management); both components also define willingness/value metric.
**Result:** one `Pricing & Packaging` component in `product-management` with 8 laws (Price ·
Tiers · Willingness · Ad-hoc · Unit · Tier · Customer · Discovered). `marketing` drops its
Pricing component (9 → 8). Pricing is a product decision (what you sell, per unit, per tier);
marketing owns the message about it.

### 3.4 Consent dedupe — `analytics/Consent` ↔ `web/Privacy`

Same law twice: *"A consent state without a version cannot answer what was agreed"* (analytics)
vs *"A consent record without a policy version cannot answer what was agreed"* (web/Privacy);
and Withdrawal appears in both. **Rule:** collection-side consent lives in `analytics/Consent`
(Field, Follows, Request, Consent Version, Withdrawal); browser-side enforcement lives in
`web/Privacy` (Refusal, Tag Itself + one `Consent Version`/`Withdrawal` record referenced, not
duplicated). No component moves.

---

## 4. Overlaps that are boundaries, not moves

| A ↔ B | Shared surface | Boundary rule |
|---|---|---|
| analytics/Experimentation ↔ statistics/Experiments | power, sample size, stopping | analytics = product experiment operations (randomisation unit, decision rule); statistics = design math |
| security/Headers ↔ web/Client Security | CSP | security owns the header contract; web owns browser-side behaviour |
| backend/Observability ↔ devops/Monitoring | metrics/logs | backend = what to emit (cardinality, identifiers); devops = what to page on (symptoms, budgets) |
| ux/Content Design ↔ copywriting/Microcopy | interface words | ux = what the interface says; copywriting = how it is said |
| copywriting ↔ marketing/Messaging | claims | copy = words; messaging = positioning/claims |
| backend/Idempotency ↔ data-engineering/Backfills and Idempotency | idempotency | request retry vs pipeline rerun |
| programming ↔ rust | code craft | language-agnostic vs Rust-specific |
| web/Presentation ↔ ui/Design Systems | tokens/layers | web = CSS implementation; ui = system design |
| reverse-engineering/Tool* ↔ ai-engineering/Tool Design | tools | design a tool vs use a tool in an investigation |

---

## 5. Borderline calls — kept as domains, and what would flip them

| Domain | Could fold into | Why it stays | What would flip it |
|---|---|---|---|
| cli | programming / backend | own canon (POSIX/CLIG), 21 laws can't be one component | if CLI were cut to 1 component (≤ 8 laws) |
| code-review | programming | reviewer's role & decision class | if merged, `programming` → 17 comps |
| rust | programming | language-specific craft, 7 comps | if the corpus stopped covering language-specific crafts |
| ios | android / mobile | different platform, language, canon | if a `mobile` domain were created |
| graphics | web | GPU craft; only WebGL is browser-specific | — |
| media | graphics | codecs/streams ≠ rendering | — |
| networking | devops / backend | protocol craft, own canon | — |
| learning | technical-documentation | cognitive science used across docs, UX, teaching | — |
| statistics | analytics / machine-learning | foundational, shared by both | — |
| machine-learning | ai-engineering | model training vs LLM systems; merging → 20 comps | if AI engineering absorbed ML |
| open-source | devops | governance/licensing/community, not operations | — |
| reverse-engineering | technical-research | investigation of systems vs research of sources; merging → 21 comps | if Tool* components moved out (→ 6 comps) |
| paid-ads, seo, copywriting | marketing | each 8–11 comps, own practitioner; merging → 20+ comps | — |
| product-management | ux | what to build vs how it works | — |

---

## 6. Optional renames (not applied)

- `reverse-engineering` → `investigation`: its 9 components are investigation method (framing,
  decomposition, evidence, coverage, tool discipline), not classic binary RE. Renaming would
  also fix the trigger mismatch.
- Its three `Tool*` components (Tool Routing, Tool Recovery, Tool Use Discipline) are generic
  agent tool-use laws; they could move to `technical-research` or `ai-engineering` (Tool Design).
  Not done — it would shrink `reverse-engineering` to 6 components and the move is not clearly
  better.

---

## 7. Result

| | Before | After |
|---|---|---|
| Domains | 35 | **34** |
| Components | 328 | **326** |
| Laws in map | 1,277 | **1,278** |
| Laws per component | 3–8 | 3–8 (3:110 · 4:151 · 5:51 · 6:11 · 7:1 · 8:2) |
| Domains with a facet problem | current-affairs, pricing, prompt | none open |

`PRINCIPLES.md` already reflects all of this. `AUDIT.md` numbers describe the corpus as it was
before the merge (35 domains / 327 components); the grades carry over — `technical-research`
now contains current-affairs' components (17% sourced) alongside its own 0%-sourced laws.
