# FORMAT: content storage and context payloads

Scope: how Lucid content (principles, guides, sources) is **stored** and how it is **rendered
into model context**. Not in scope: discovery, triggering, install, routing — that comes after
the content format is settled.

Prototype: `plan/format/` (`store/ui/*.jsonl` → `compile.py` → `out/ui/*`).

---

## 1. Rules the format obeys

1. **Two layers, never mixed.** *Store* = canonical, machine-first, lives in git. *Payload* =
   what enters the model's context, compiled from the store, never hand-edited.
2. **One record per component-law / per guide / per work — never one file per principle.**
   File-per-record is the tax: today 26% of the corpus's tokens are frontmatter + "Stated by /
   Sourced from / Cited by" boilerplate.
3. **Payloads are telegraphic.** No prose connectors, no markdown headings/bold/tables, no
   hedging. Fixed field order, short labels. Only two markdown artifacts survive: `SKILL.md`
   YAML frontmatter (the harness contract) and code fences (code integrity).
4. **Dedupe by construction.** Sources: one record per work (today 995 notes → 440 works).
   Backlinks are computed by the compiler, never stored. Shared text (the preamble) lives once
   in `meta.json`.
5. **Never compress what must be exact**: code, URLs, quotes, IDs, law names.
6. **The compiler is the only writer of payloads.** Gate and updater read/write the store only.

---

## 2. Layer 1 — the store: `corpus/<domain>/` as JSONL

```
corpus/ui/
├── meta.json         {"name","description","preamble","updated"}
├── components.jsonl  {"id":"Layout","laws":["Proximity","Similarity",...]}
├── laws.jsonl        {"id":"ui.layout.proximity","component":"Layout","name":"Proximity",
│                      "law":"...","why":"...","do":"...","break":"...",
│                      "guides":["layout/group-related-fields"],"src":["wikipedia-gestalt"]}
├── guides.jsonl      {"id":"layout/group-related-fields","component":"Layout","title":"...",
│                      "description":"...","principles":["Proximity",...],
│                      "when":["..."],"do":["..."],"code":[["html","..."]],
│                      "pitfalls":["..."],"verify":["..."],"sources":["wikipedia-gestalt"],
│                      "updated":"2026-12-15"}
└── sources.jsonl     {"id":"wikipedia-gestalt","kind":"practitioner","url":"...",
                       "title":"...","quote":"...","locator":"..."}
```

Rules: one JSON object per line, UTF-8, no pretty-print, LF. Stable IDs: law
`<domain>.<component>.<law>` kebab; guide `<component>/<slug>`; source `<slug>`. `guides` in a
law and `principles` in a guide are **names**, not IDs — the name is the citation vocabulary
("proximity is broken here"). `src`/`sources` are source IDs. Planned guides are referenced by
id and flagged by the compiler (`?`) until the record exists.

Why JSONL:

| Alternative | Why not |
|---|---|
| Markdown files per record (today) | frontmatter + backlinks + headings = 26% token tax; 2,718 files; fragile parsing |
| SQLite as the store | binary, not diffable in git; fine as a *derived runtime index* (`lucid.db`), not as source of truth |
| Pretty JSON | multi-line records, line-diff noise |
| Short 1-letter keys | measured only −5% bytes on `laws.jsonl`; not worth the indirection |

---

## 3. Layer 2 — compiled payloads (what the model reads)

All produced by `compile.py`; deterministic; `out/` is disposable.

### 3.1 `SKILL.md` (harness contract — the only file with prose)

```markdown
---
name: ui
lucid: domain
agent_created: true
description: |
  <trigger block: MANDATORY … Trigger immediately for: … DO NOT trigger for: …>
---

ui | laws per component | guide lookup: lucid guide show ui/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from
a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state
the reason.

COMPONENTS
Layout: Proximity, Similarity, Common Region, Continuity, Closure, Alignment, Breakpoints, One Grid, Scale, Overflow, Chrome Budget, Stacking Order
Colour: Contrast, Naming, Ramp, Redundancy, Elevation
…

GUIDES
layout/group-related-fields = Group related fields so the form reads without borders
…

PAYLOADS
lucid laws ui/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show ui/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
```

No headings, no tables, no bold. The `COMPONENTS` map is kept in full: law names visible for
free are what let the model judge before any tool call. The guide index carries id + title only
— its `[principles]` list is dropped from `SKILL.md` (it stays in the guide payload) so the body
holds the budget with 9 guides (450 tokens for the 7-component pilots; the budget is 700 since the 8–17-component domains landed); every law is already named in `COMPONENTS`.

### 3.2 Laws payload — `lucid laws ui/Layout`

```
ui/Layout | 6 laws | guides: layout/destructive-action-separation?, layout/implied-grid?, layout/align-labels-and-controls?
Proximity | law: Elements that belong together sit closer to each other than to anything else. | why: The eye reads the gap before the label; cheapest grouping cue — one spacing token, no DOM. | do: Check the gap before adding a divider. Between-group ≥ 2× between-field ≥ 2× label-to-control (e.g. 4/8/48px). | break: Distance as message: destructive action set apart; dense table scans by column. State the reason; unintended crowding is a defect. | guides: layout/group-related-fields, layout/destructive-action-separation? | src: wikipedia-gestalt
Similarity | law: … | why: … | do: … | break: … | guides: … | src: wikipedia-gestalt
…
```

One law per line, pipe-separated, fixed field order. `?` = planned guide. Empty `src` prints `-`
and the compiler warns — the format surfaces evidence gaps instead of hiding them.

### 3.3 Guide payload — `lucid guide show ui/layout/group-related-fields`

```
ui/layout/group-related-fields | Group related fields so the form reads without borders
principles: Proximity, Similarity, Common Region, Alignment | updated: 2026-12-15
WHEN: form/settings with >5 fields feels like a wall; about to add cards, dividers, or section borders; NOT: single-field form, search bar, filter panel
DO:
1. Group by user task, not data model; headings = the group names (Profile, Notifications, Danger zone).
2. DOM order = visual order; tab order follows DOM.
…
CODE html:
```html
<form class="settings" …>…</form>
```
CODE css:
```css
.settings { … }
```
PITFALLS:
- Borders doing proximity's job → noise; fix gaps first, enclose only what needs it.
…
VERIFY:
- Squint test (blur or 25% zoom): reads as 3 groups, not 20 equal fields.
…
SRC: wikipedia-gestalt, wcag-1-3-1
```

### 3.4 Source payload — `lucid src ui/wikipedia-gestalt` (loaded only when citing)

```
wikipedia-gestalt | practitioner | https://en.wikipedia.org/wiki/Gestalt_psychology | "Perceptual grouping is the process that determines how organisms perceive some parts of their perceptual fields as being more related than others, using such information for object detection ." | Gestalt psychology, Wikipedia
```

---

## 4. Field rules

| Field | Rule |
|---|---|
| `law` | ≤ 160 chars, one sentence, the invariant |
| `why` | one sentence, the failure it prevents — never dropped (it is what makes the law stick) |
| `do` | ≤ 2 sentences, the default move, measurable where possible |
| `break` | ≤ 2 sentences: what an intentional break looks like + what justifies it |
| `when` | 2–3 triggers in user words + `NOT:` exclusions |
| `do` (guide) | 3–7 steps, imperative, ≤ 30 words each |
| `code` | 1–2 blocks, complete and runnable as the reference; never truncated |
| `pitfalls` | 3–8 items, each `what breaks → why` |
| `verify` | 3–8 items, each observable (test, command, measurement, squint test) |
| wording | no "consider", no "should probably", no adjectives without a check |

---

## 5. Measured results (prototype, `cl100k_base`)

| Payload | Baseline (markdown) | Tokens | Compiled | Tokens | Δ |
|---|---|---|---|---|---|
| `SKILL.md` | `plan/example-ui/SKILL.md` | 861 | `out/ui/SKILL.md` | **583** | −32% |
| `SKILL.md` | repo `ui/SKILL.md` + `Default.md` | 1,473 | same | **583** | −60% |
| Layout laws | `example-ui` Layout.md + 3 law records (3 laws) | 1,410 | `out/ui/laws/Layout.txt` (6 laws) | **714** | −49% (per law 470 → 113) |
| Guide | `example-ui` guide markdown | 1,856 | `out/ui/guides/…txt` | **1,322** | −29% |
| — guide prose | markdown prose | 1,107 | compiled prose | **585** | −47% |
| — guide code | markdown code | 749 | compiled code | **737** | unchanged (kept verbatim) |
| **Per-task load** (Layout) | repo: 17 files (SKILL+Default+Layout+8 principles+6 notes) | **3,363** | 3 payloads (SKILL + laws + guide) | **2,635** | **−22%** with 6 laws incl. break clauses + full guide + 2 code blocks |

Compiled `SKILL.md` breakdown: frontmatter 200 + body 383. Law line: 99–132 tokens (avg 113).
Guide: 737 code + 585 prose/labels.

Whole corpus today: **338,494 tokens / 2,718 files** — 87,094 (26%) frontmatter + backlink
boilerplate; 1,323 principle files avg 81 tokens each; 995 source notes pointing at 440 works.
The store removes the per-file tax and the duplicate source notes; the compiler keeps the
payloads inside budgets.

---

## 6. What the compiler and gate enforce

- `guide.principles` resolve to law records in the same domain → error otherwise. A guide may
  apply laws owned by another component of its domain, but the owning law's `guides` list must
  name the guide back (law ↔ guide symmetry is checked in both directions).
- `guide.sources` ⊆ `sources.jsonl` → error otherwise.
- `law.guides` missing from store → warning + `?` suffix (planned) in the compiler; **gate v2
  fails** on a planned guide.
- `law.src` empty → warning in the compiler (prints `-`); **gate v2 fails** (every law grounded).
- component law names without records → one summary warning (pilot slice); gate fails.
- **Token budgets (fail the build when exceeded):** `SKILL.md` body ≤ 700 (raised from 450 when domains with 8–17 components landed; the 7-component pilots measure 374 and 412); law line ≤ 140;
  guide payload ≤ 1,600; source line ≤ 120. Enforced by `compile.py` (`check_budgets`) and
  reported by `gate.py`.

`plan/format/gate.py` v2 is the fail-closed validator over the store; it never parses payloads.
It checks: meta + SKILL description contract (`MANDATORY`, `Trigger immediately for:`,
`DO NOT trigger for:`); 3–8 laws per component; law id `<domain>.<component>.<name>`; law ≤ 160
chars and declarative; why/do/break present; src resolves; guide id `<component>/<slug>`; when
2–4; do 3–7 steps ≤ 30 words; pitfalls 3–8; verify 3–8; ≥ 1 code block; sources resolve with
locators, no duplicate quotes, no publisher stubs; every component has ≥ 1 guide; every law is
served by ≥ 1 existing guide; law ↔ guide symmetry; all four token budgets. Exit 0 pass, 1 fail;
`--json` prints the `{ok, command, data}` envelope.
`out/` is disposable: regenerated by the compiler from the store, never hand-edited.

---

## 7. Prototype layout

```
plan/format/
├── compile.py                 # store → payloads + validation + token budgets + token report
├── gate.py                    # gate v2: fail-closed store validation (coverage, symmetry, budgets)
├── store/ui/                  # prototype slice: meta, 1 component, 6 Layout laws, 1 guide, 2 works
└── out/ui/                    # SKILL.md, laws/Layout.txt, guides/layout/group-related-fields.txt

corpus/<domain>/               # the real store (pilot: rust, cli)
out/<domain>/                  # compiled payloads for every domain in corpus/
```

```bash
python3 plan/format/gate.py --store corpus                 # all domains, fail-closed
python3 plan/format/gate.py --store corpus --domain rust --json
python3 plan/format/compile.py --store corpus/rust --out out/rust
python3 plan/format/compile.py --store corpus/cli  --out out/cli
python3 plan/format/compile.py --compare                   # prototype slice vs markdown baselines
```

## 8. Decisions for you

1. **`why` in the law line** costs ~20 tokens/law — keep it (recommended: it is the justification
   that makes the law stick) or drop to `law | do | break`?
2. **Component→law map in `SKILL.md`** costs ~180 tokens — keep full (recommended: the model sees
   every law name for free) or trim to component names only and let `lucid laws` fetch?
3. **Token budgets** — accept `SKILL.md` body ≤ 700, law line ≤ 140, guide ≤ 1,600?
4. **Store keys** — long keys kept (short keys measured only −5% bytes).
