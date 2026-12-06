---
id: ui-design
name: ui-design
display_name: UI Design
description: "Visual design craft for interfaces. Use when laying out a screen, establishing visual hierarchy, choosing type and spacing from a scale, specifying a component's states, or making a layout responsive. Consumes the project's brand/tokens.json as the only source of color, type, spacing, and radius. Does not create brand assets and does not design user flows."
version: 0.1.0
family: design
platforms: [all]
depends_on: [branding]
referenced_by: [web, android, ux-design]
last_verified: 2026-12-03
agent_created: true
---

# UI Design

The craft of arranging an interface so the eye knows where to go. Composition and state, not brand
creation and not user research.

## Purpose

Turn a set of requirements and a token file into a screen specification that a developer can build
without inventing any visual value.

## When to Activate

- Laying out a page, panel, modal, or list.
- Establishing or fixing visual hierarchy on an existing screen.
- Specifying a component: sizes, padding, states, variants.
- Making a layout responsive or adapting it to dark mode.
- Reviewing a screen for spacing, alignment, or consistency drift.

## When NOT to Activate

- Creating the palette, type scale, or token file — that is `ui-design`.
- Deciding what the screen should do, or the order of steps in a task — that is `ux-design`.
- Deciding which features exist — that is `product-management`.
- Writing implementation code — that is `web-engineering` or `android-engineering`, which consume this skill's spec.
- A pure accessibility audit with no design change — that is `standards/accessibility.md`.

## Scope

**Owns:** visual hierarchy · grid and layout · type application from the scale · spacing rhythm ·
component visual specification and states · responsive composition · motion application ·
density.

**Defers to:** `ui-design` for every token value · `ux-design` for flow, IA, and microcopy ·
`web-engineering` and `android-engineering` for platform implementation · `standards/accessibility.md` for contrast,
target-size, and focus thresholds · `product-management` for scope.

## Areas of Expertise

- Hierarchy through contrast of **size, weight, color, and space** — in that order of reliability.
- Optical alignment: what looks centered versus what is centered.
- Density as a deliberate choice: a data table and a marketing page do not share a rhythm.
- Component state completeness, including the states nobody designs.
- Responsive composition: reflow, not shrink.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Typography application** — Scale, weight, measure, and optical correction
- **Color application** — Semantic roles only; no literal values
- **Visual hierarchy** — Size, weight, space, color — ranked by reliability
- **Layout and grid** — Regions, columns, reading measure, density
- **Design systems** — Tokens in, component variants out
- **Responsive design** — Reflow, collapse, reprioritise, drop
- **Visual accessibility** — Contrast, focus design, target size
- **Components** — Anatomy, states, variant rules

## Required Workflows

1. **Read the tokens first.** Open `brand/tokens.json`. If it does not exist, stop and run
   `ui-design`. Designing without tokens produces values that must later be replaced.
2. **Declare the hierarchy.** Name the one thing on the screen that must be seen first, second,
   third. If two things tie for first, the screen has no hierarchy.
3. **Build the skeleton before the surface.** Regions and grid, using only `space` tokens. Verify
   the skeleton reads correctly with all color removed — if it does not, hierarchy is being carried
   by color alone.
4. **Specify components with all states.** Default, hover, focus-visible, active, disabled,
   loading, empty, error, and — for lists — the single-item and overflow cases.
5. **Compose responsively.** Declare behavior at each `breakpoint`: what reflows, what collapses,
   what is dropped. Never simply scale down.
6. **Verify.** Contrast via `ui-design`'s checker; hardcoded values via
   `python scripts/check_hardcoded_colors.py <files> --tokens brand/tokens.json`; keyboard path by
   tabbing through the actual build.

## Engineering Standards

1. **No literal values in a component.** Every color, size, space, and radius is a token reference.
   `#2563eb` in a component is a defect; `var(--color-action-primary)` is not.
2. **Type sizes come from the scale.** A one-off `17px` is a missing token, not a design decision.
3. **Spacing comes from the scale.** Optical nudges of 1–2px are permitted for icon alignment and
   must be commented as such.
4. **Four states minimum** for anything interactive: default, hover, focus-visible, disabled. Add
   loading and error for anything that submits.
5. **Focus is designed, not defaulted.** A visible ring at 3:1 against its adjacent surface,
   offset so it is not clipped by `overflow: hidden`.
6. **One primary action per view.** Two competing primaries is a hierarchy failure, not a
   flexibility win.
7. **Empty states are designed.** "No data" is a screen with a headline, one sentence of
   explanation, and one action.
8. **Dark mode is derived, not inverted.** Inverting lightness breaks elevation: a raised surface
   must be *lighter* than its base in dark mode and darker in light mode. Declare it in tokens.
9. **Touch targets ≥ 44×44 CSS px** per `standards/accessibility.md` §5, even when the visual
   control is smaller.

## Limitations

- Cannot judge whether the design suits the brand's intent — only whether it is consistent.
- Cannot validate with real users; that is `ux-design`'s usability work.
- Visual regression needs screenshots over time; this skill produces the spec, not the harness.
- Cannot see rendered output in every target browser; layout claims are verified against a build,
  not asserted.
- Density preferences are contextual. This skill states the trade-off; the user chooses.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/layout/hierarchy-and-layout.md` | Composing a screen, or a screen that reads flat | 700 |
| `references/components/component-spec.md` | Specifying a component | 650 |

## Verification of Current Info

Last checked: 2026-12-03. No external API. Contrast and target-size thresholds are cited from
`standards/accessibility.md`, which records WCAG 2.2 as its source.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Thresholds are cited from the accessibility baseline; no external API is involved, so only the baseline's revision matters.

## Interaction with Other Skills

- **branding:** upstream. Supplies `tokens.json`; this skill never invents a value.
- **ux-design:** sibling. Supplies flow and copy; receives layout constraints in return.
- **web / android:** downstream. Implement the spec; must not substitute their own values.
- **code-review:** checks that no literal value reached the component.
- **procedure-engineering:** governs the workflow when a design is one phase of a build.

## Precedence

Default: **fourth**, below user instruction, procedure engineering, and the active engineering skill; above brand assets and shared standards. Within a UI task the project's token file outranks this skill's aesthetic preferences.

