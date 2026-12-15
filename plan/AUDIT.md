# AUDIT: are the principles good laws?

Audit of all 35 domains / 327 components / 1,323 existing principles against the principle
contract (PLAN.md P1–P7), plus the law map (`PRINCIPLES.md`) after closing the gaps it found.
Script: heuristic pass over `references/lucid-skills/skills/`; numbers reproducible from the repo.

---

## 0. Verdict

**The law map is complete; the existing principles are law-shaped but mostly ungrounded.**

| Check | Result |
|---|---|
| Components covered by the law map | 327 / 327 → **328 / 328** after the `ui/Layout` split |
| Laws per component in map | min 3, max 8 — 3:113 · 4:154 · 5:48 · 6:11 · 8:2 (cap 3–8 holds) |
| Total laws in map | **1,277** (existing 1,323 → renamed / added / retired) |
| Statements that read as laws (declarative invariants) | **1,312 / 1,323 = 99%** — only 11 start with an imperative (tip-flavoured) |
| Principles with a source (`Sourced from`) | **351 / 1,323 = 27%** ← the real problem |
| Knowledge notes that are publisher stubs | **219 / 995** |
| Principles with `Breaking it, on purpose` | **0 / 1,323** — format gap, every law needs one (P4) |
| Domains with zero sourced principles | **4**: marketing, paid-ads, seo, technical-research |
| Domains fully grounded (≥ 90% sourced, 0 stubs) | **12** (285 laws) |
| Name collisions inside a domain | ui: Proximity ×3, Scale ×2, Elevation ×2, Rank ×2 · database: Metadata Deletion ×2 |
| Thin components (2 laws) | 9 in reverse-engineering → **+1 law each added to map** |
| Over-cap component | `ui/Layout` had 12 laws → split into `Layout` (6) + `Responsive Layout` (6) |

The good news: the corpus does not have a form problem. It writes invariants, not tips. What it
lacks is **evidence** (73% of principles cannot be traced to a locator quote), **the break
clause** (none exist), and **citable names** in many domains (fragments like `Attention`,
`Diff`, `Unanswered`, `Path`, `Ticket`, `Things`, `Four`, `Wait`).

---

## 1. Scorecard — all 35 domains

Grades: **A** grounded (≥ 90% sourced, 0 stubs) · **B** partial (≥ 90% sourced but stubs, or
15–90% sourced) · **C** mostly ungrounded (1–9%) · **D** zero sourced.
*Map work* = existing principle names kept / new names in map / existing names dropped (rename or
retire) — the size of the naming cleanup per domain.

| Domain | Comp | Laws | Sourced | Stubs/notes | Grade | Map kept/new/drop | Action |
|---|---|---|---|---|---|---|---|
| cli | 7 | 21 | 100% | 0/14 | **A** | 21/5/0 | format rewrite only |
| data-engineering | 8 | 24 | 100% | 0/17 | **A** | 23/1/1 | format rewrite only |
| graphics | 7 | 23 | 100% | 0/15 | **A** | 14/10/9 | format rewrite only |
| ios | 7 | 22 | 100% | 0/15 | **A** | 20/3/2 | format rewrite only |
| learning | 7 | 21 | 100% | 0/14 | **A** | 19/2/2 | format rewrite only |
| machine-learning | 7 | 23 | 100% | 0/16 | **A** | 23/0/0 | format rewrite only |
| media | 7 | 22 | 100% | 0/15 | **A** | 19/3/3 | format rewrite only |
| networking | 7 | 22 | 100% | 0/15 | **A** | 21/1/1 | format rewrite only |
| open-source | 7 | 23 | 100% | 0/18 | **A** | 23/0/0 | format rewrite only |
| programming | 10 | 39 | 100% | 0/19 | **A** | 39/0/0 | format rewrite only |
| rust | 7 | 22 | 100% | 0/15 | **A** | 22/0/0 | format rewrite only |
| statistics | 7 | 23 | 100% | 0/17 | **A** | 23/0/0 | format rewrite only |
| reverse-engineering | 9 | 18 | 100% | 18/44 | **B** | 17/1/1 | rewrite + upgrade 18 stubs; +1 law × 9 components (done in map) |
| ui | 12 | 68 | 19% | 17/52 | **B** | 62/5/1 | rewrite + backfill 17 stubs; Layout split (done); resolve 4 collisions |
| current-affairs | 6 | 18 | 17% | 8/19 | **B** | 5/14/13 | rewrite + backfill 8 stubs |
| ux | 9 | 43 | 16% | 3/42 | **B** | 37/4/6 | rewrite + backfill |
| architecture | 11 | 59 | 7% | 8/31 | **C** | 37/21/22 | backfill evidence first |
| qa-testing | 11 | 35 | 6% | 11/31 | **C** | 15/19/20 | backfill |
| product-management | 9 | 38 | 5% | 2/25 | **C** | 19/14/19 | backfill |
| devops | 9 | 47 | 4% | 6/23 | **C** | 11/28/36 | backfill + rename |
| backend | 14 | 58 | 3% | 4/43 | **C** | 51/7/7 | backfill (high priority) |
| security | 12 | 62 | 3% | 3/38 | **C** | 30/25/32 | backfill (high priority) |
| language | 12 | 62 | 3% | 1/45 | **C** | 7/40/55 | backfill + rename |
| technical-documentation | 8 | 33 | 3% | 4/21 | **C** | 23/8/10 | backfill |
| ai-engineering | 13 | 53 | 2% | 11/40 | **C** | 1/52/52 | backfill + rename (names are fragments) |
| analytics | 8 | 41 | 2% | 3/28 | **C** | 2/30/39 | backfill + rename |
| copywriting | 10 | 41 | 2% | 16/32 | **C** | 8/33/33 | backfill + rename |
| database | 13 | 66 | 2% | 13/37 | **C** | 51/12/14 | backfill; resolve Metadata Deletion ×2 |
| android | 14 | 71 | 1% | 24/50 | **C** | 2/61/69 | backfill + rename (worst stub ratio) |
| code-review | 7 | 23 | 9% | 0/22 | **C** | 5/18/18 | backfill + rename |
| web | 17 | 69 | 1% | 26/72 | **C** | 68/1/1 | backfill; 0 modern-platform coverage (see audit v1) |
| seo | 11 | 44 | 0% | 15/39 | **D** | 33/9/11 | full backfill |
| marketing | 9 | 36 | 0% | 14/27 | **D** | 12/17/24 | full backfill |
| paid-ads | 8 | 32 | 0% | 12/29 | **D** | 9/19/23 | full backfill |
| technical-research | 7 | 21 | 0% | 0/15 | **D** | 15/11/6 | full backfill; Source Triage gains the 6 acquisition criteria (Authority · Currency · Relevancy · Accuracy · Objectivity · Coverage) |

Totals: 12 A (285 laws) · 4 B (147 laws) · 15 C (758 laws) · 4 D (133 laws) = 1,323 existing
laws audited. (The map adds 3 laws to reverse-engineering and 1 to Source Triage, and splits
Layout → 328 components / 1,277 laws.)

---

## 2. The acceptance checklist (what "good" means, per component)

A component is **done** when the gate proves all of these:

1. **Count** — 3–8 laws, each a named law of the component.
2. **Name** — citable in a review sentence ("proximity is broken here"); no fragment names
   (`Attention`, `Diff`, `Ticket`, `Things`, `Four`, `Wait` fail).
3. **Law** — declarative invariant ≤ 160 chars; an imperative tip ("Use a timeout") fails.
4. **Why** — one sentence, the failure it prevents.
5. **How it guides** — the default move in practice (the `→` action line today, rewritten as a
   checkable move).
6. **Breaking it, on purpose** — what a deliberate, selective break looks like and what
   justifies it (P4). Missing on 1,323/1,323 today.
7. **Served** — ≥ 1 guide cites the law (`principles: [...]`); the law names its guides.
8. **Grounded** — `Sourced from` a locator note (`url` + verbatim `## Locator` quote).
   Publisher stub = hard failure. No law ships unsourced unless the map marks it `+` and the
   record cites the craft canon (e.g. Gestalt, CRAAP).
9. **No collision** — a name reused across components inside a domain is either the same law
   (one shared record) or renamed.

---

## 3. Remediation plan

**Phase 0 — map gaps (done in this pass).**
- `reverse-engineering`: 9 components had 2 laws → added a third each (`Gap Named`,
  `Independent Check`, `Provenance Stated`, `Stop Condition`, `One Question`,
  `One Question Per Piece`, `Alternative Route`, `Instrument Fit`, `Limit Recorded`).
- `ui/Layout` 12 laws → split: `Layout` = Proximity · Similarity · Common Region · Continuity ·
  Closure · Alignment; new `Responsive Layout` = Breakpoints · One Grid · Scale · Overflow ·
  Chrome Budget · Stacking Order. Map is now 328 components / 1,277 laws, min 3 / max 8.
- Map stats verified: 35 domains, 328 components, 1,277 laws.

**Phase 1 — 12 A domains (285 laws, 100% sourced).** Mechanical rewrite to the record format:
add `why` / `how it guides` / `break` / `guides` / `src`; keep names; no new research. These 12
are also the pilot for the compiler + gate (rust, cli, data-engineering, graphics, ios, learning,
machine-learning, media, networking, open-source, programming, statistics).

**Phase 2 — 4 B domains (147 laws).** `ui` (resolve 4 name collisions + 17 stubs), `ux`,
`current-affairs`, `reverse-engineering` (18 stubs). Rewrite + backfill in one pass.

**Phase 3 — 15 C + 4 D domains (848 laws).** Evidence backfill before rewrite; order by usage:
`web` → `backend` → `security` → `database` → `architecture` → `devops` → `qa-testing` →
`code-review` → `ai-engineering` → `analytics` → `seo` → `ux` → `copywriting` → `marketing` →
`paid-ads` → `product-management` → `technical-documentation` → `technical-research` →
`current-affairs` → `language` → `android`.
For each: updater loop runs the domain (fetch sources → locator notes → law records with
break clause), then `lucid gate` + eval. Domains with fragment names (ai-engineering, android,
language, analytics, devops, copywriting) take the map's renames.

**Gate to advance any phase:** the 9-point checklist above passes for every component of the
domain; eval recorded.

---

## 4. Open question from the audit

**Name collisions inside a domain** — `ui` has Proximity ×3 (Layout, Spacing, Visual Hierarchy),
Scale ×2, Elevation ×2, Rank ×2; `database` has Metadata Deletion ×2 (Data Retention,
Partitioning). Two ways out:
- **(a) component-scoped names** — same word, separate law records, cited as
  `ui/Layout/Proximity` (keeps the corpus's structure; three records to maintain);
- **(b) shared law record** — one `Proximity` law listed by three components (single source, but
  components no longer own their laws 1:1).

Recommendation: **(a)** — the components use the law differently (Spacing applies proximity to a
scale; Visual Hierarchy uses it to rank), and the gate already scopes names per component.
