---
id: branding
name: branding
display_name: Branding
description: "Methodology and scaffolding for a per-project brand system. Use when a project has no brand assets yet, when existing assets must be captured as machine-readable design tokens, or when colors, type, spacing, and voice need to be consistent across screens. Produces brand/tokens.json, brand/guidelines.md, and brand/voice.md, and enforces WCAG contrast on every declared color pair. Consumes existing assets when they exist; scaffolds from scratch when they do not."
version: 0.1.0
family: design
platforms: [all]
depends_on: []
referenced_by: [ui-design, ux-design, web, android, technical-documentation]
token_budget: 2000
last_verified: 2026-12-03
update_status: active
sources: []
agent_created: true
---

# Branding

Brand is **per project, never global**. One project's palette must not leak into another. This
skill produces the machine-readable artifacts that other skills consume, and nothing else — it
does not lay out screens.

## Purpose

Turn a brand — existing or new — into `brand/tokens.json` plus written guidelines, so that every
visual decision downstream has one source of truth instead of an argument.

## When to Activate

- A UI task is starting and `brand/tokens.json` does not exist.
- The user supplies brand assets (palette, fonts, logo, an existing site) to be applied.
- Colors, type, or spacing drift across screens and need one source.
- Voice or tone must be defined before writing UI copy.
- A token change is proposed and its contrast impact must be checked.

## When NOT to Activate

- Laying out a page, choosing a grid, or building a component — that is `ui-design`.
- Writing microcopy for a flow — that is `ux-design`, using `brand/voice.md` as input.
- Choosing what the product should do — that is `product-design`.
- A one-off visual with no consumer and no reuse. Tokens for a single throwaway diagram are
  overhead; say so and proceed without them.
- The project already has a complete token file and the task only reads from it.

## Scope

**Owns:** brand asset ingestion · token taxonomy and naming · `tokens.json` generation ·
palette accessibility (contrast) · typography scale · voice and tone guidelines · logo usage rules.

**Defers to:** `ui-design` for layout, hierarchy, and component composition · `ux-design` for
microcopy and interaction flows · `web` and `android` for platform implementation of tokens ·
`technical-documentation` for the prose structure of `guidelines.md` ·
`standards/accessibility.md` for the contrast thresholds themselves.

## Areas of Expertise

- Token taxonomy: primitive → semantic, and why one layer is never enough.
- Palettes that are accessible by construction, not by later patching.
- Type scales with a stated ratio and a legibility floor.
- Voice defined as rules a writer can apply, not adjectives.
- Ingesting an existing brand without flattening it into defaults.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Brand strategy and naming** — Positioning, name, and the rules that follow from them
- **Logo system** — Variants, clear space, minimum size, permitted backgrounds
- **Color system** — Primitive ramps, semantic mapping, contrast pairs
- **Typography** — Family selection, scale ratio, weight and line-height limits
- **Iconography and imagery** — Icon grid, stroke consistency, photographic treatment
- **Motion** — Duration and easing tokens, reduced-motion behavior
- **Tone of voice** — Operational voice rules and per-situation tone
- **Accessibility, guidelines, and application** — WCAG thresholds, `guidelines.md`, token distribution, consistency enforcement

## Required Workflows

### 1. Establish which mode

Ask once, with two options:

> Existing brand assets, or scaffold a new system?

Do not infer: an existing logo and marketing site need ingestion; a greenfield prototype needs
scaffolding. Getting this wrong wastes the exercise.

### 2. Ingest (existing assets)

Collect: hex values, font families and weights, logo files, spacing rhythm, radius and shadow
habits, and three examples of the voice. Map each into the taxonomy, preserving intent. Where the
source is inconsistent, record the inconsistency in `guidelines.md` rather than silently picking a
winner. Detail: `references/ingestion/ingestion.md`.

### 3. Scaffold (new system)

```bash
python scripts/scaffold_brand.py --target ./brand --name "Project" --primary "#2563eb"
```

Writes `brand/tokens.json`, `brand/guidelines.md`, `brand/voice.md`, and `brand/logo/`. Text colors
are chosen algorithmically against their surfaces so the default output passes contrast.

### 4. Validate

```bash
python scripts/validate_tokens.py brand/tokens.json
python scripts/contrast_check.py brand/tokens.json
```

`validate_tokens.py` checks structure, formats, and reference integrity. `contrast_check.py`
resolves every declared `contrast.pairs` entry and fails on any pair below its threshold.

### 5. Hand off

Name the file paths in the report. Downstream skills read `brand/tokens.json`; they never restate
hex values.

## Engineering Standards

1. **Two layers, not one.** `primitive` holds raw values; `semantic` maps intent (`surface.base`,
   `text.muted`) onto primitives. Components reference semantic tokens only. A component that
   references `blue.500` directly cannot be re-themed.
2. **No color without a declared pair.** Every foreground ships with its intended background in
   `contrast.pairs` and a `min` ratio; an undeclared pair is an untested pair.
3. **Contrast is computed, not eyeballed.** `#22c55e` on white looks fine and is 2.28:1.
4. **Never encode meaning in color alone** — `standards/accessibility.md` §4.
5. **Scale, not ad hoc sizes.** Type sizes come from a ratio (1.125, 1.2, or 1.25); spacing from a
   4px or 8px base. Arbitrary values are how a design system rots.
6. **Voice rules are testable.** "Use the second person" is a rule; "be friendly" is a mood.
7. **Tokens are versioned.** A breaking rename is a major version with a migration note.

## Limitations

- Cannot judge whether a brand is *good*, only whether it is consistent and accessible.
- Cannot extract a palette from a raster logo reliably; sample the brand's own published values.
- Contrast checking is static: it cannot see a color composited over a photo or a gradient.
  Those cases need manual sampling and must be noted as such.
- Font licensing is the user's responsibility; this skill records family names, not rights.
- Tokens do not enforce themselves. `ui-design` supplies the check for hardcoded values.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/tokens/token-taxonomy.md` | Designing or extending a token set | 800 |
| `references/contrast/contrast-math.md` | A contrast check failed or a value is disputed | 600 |
| `references/ingestion/ingestion.md` | Mode is "existing assets" | 700 |

## Verification of Current Info

Last checked: 2026-12-03 against WCAG 2.2 SC 1.4.3 and 1.4.11 as reproduced in
`standards/accessibility.md`. The formula lives in `scripts/contrast_check.py` and is pinned by
`tests/test_brand.py` (black on white = 21:1).

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Contrast thresholds are re-checked against the current WCAG revision; the checker's own arithmetic is pinned by tests.

## Interaction with Other Skills

- **ui-design:** consumes `tokens.json`; owns layout and components. Supplies the hardcoded-color
  check that keeps components honest.
- **ux-design:** consumes `voice.md`; owns microcopy and flows.
- **web / android:** implement tokens in the platform's idiom (CSS custom properties, Compose
  theme). Neither may invent a value.
- **procedure-engineering:** governs the workflow when branding is one phase of a larger task.
- **technical-documentation:** structures `guidelines.md` if it grows past a page.

## Precedence

Default: **fourth** as a design skill, below user instruction, procedure engineering, and the active engineering skill. The `brand/` artifacts this skill produces then rank **fifth**, above shared standards, for every UI-facing consumer.

