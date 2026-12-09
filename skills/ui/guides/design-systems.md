---
id: design-systems
component: design-systems
domain: ui
summary: Tokens are the contract; without them a design system is a folder of screenshots.
load_when: Starting a design system, or one has drifted from the product — "every page looks different".
bends_when: the product has one surface — tokens are overhead, and the contract they enforce is between a team and itself
sources: [dtcg, material, atomic-design]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A token layer is a contract between things that change at different rates.** Palettes rebrand, roles shift meaning, and components are rebuilt; letting one read another directly couples all three. → Layer primitives, semantics and components, and lint the boundaries.

**A token that exists only in a document is a suggestion.** Three platforms reading the same written rule implement three slightly different values. → Ship tokens as data and generate each platform from one source.

**Versioning is what lets consumers stay behind voluntarily.** Without versions they pin or fork, and the fork becomes the system. → Version semantic changes and provide a deprecation path.

**A system that only its owners can extend gets bypassed.** The bypass solves someone's problem today and becomes the de facto system tomorrow. → Publish a path to propose, review and adopt components.

**A system's cost is justified by the number of consumers it serves.** On one product and one surface the contract is between a team and itself, and the ceremony outweighs it. → Scale the machinery to the number of surfaces.

## What good looks like

Three layers that change at different rates: primitive tokens (the ramp), semantic tokens (the roles),
and components that read only the semantic layer. A rebrand touches primitives; a new component
touches components; neither requires the other.

## How to

1. **Layer the tokens.** Primitive (`blue-600`), semantic (`colour-action`), component
   (`button-bg: colour-action`). Components that read primitives directly are why a theme change
   becomes a refactor.
2. **Ship the tokens as data, not as a document.** The Design Tokens Format is an interchange format;
   emitting CSS variables, Swift, and Compose from one source is what stops three platforms drifting.
3. **Version the system.** Semantic changes are major, additions are minor, and a component API change
   needs a deprecation path. Without versioning, consumers pin and fork.
4. **Govern by contribution, not by gatekeeping.** A published path to propose, review, and adopt a
   component. Systems that only the central team can extend get bypassed, and the bypass becomes the
   de facto system.
5. **Measure adoption and drift.** Count components rendered from the system versus local one-offs.
   Drift is invisible until you count it.
6. **Document the reason, not just the rule.** "Buttons are 44px minimum because of touch targets"
   survives a redesign; "buttons are 44px" gets overridden by the next designer with an opinion.
7. **Build from atoms to pages.** Atomic Design names five levels — atoms, molecules, organisms,
   templates, pages — and argues for assembling upward rather than deconstructing comps. Test the
   system with pages of real content.

## Worked example

```
tokens/primitive.json   {"blue.600": {"$value": "#1f6feb"}}
tokens/semantic.json    {"colour.action": {"$value": "{blue.600}"}}
build/                  css/variables.css, Swift Tokens.swift, Compose Tokens.kt

Component rule: read semantic only.
Lint: a component referencing a primitive token fails CI.
```

The lint is the part that keeps the layering real. Without it the third layer erodes in a quarter.

## Variations

- **Single product** — a token file and a component library in the same repo is enough. Ceremony is
  the failure mode for a team of five.
- **Multi-brand** — semantic layer stays fixed, primitives swap per brand. This is the case the layering
  exists for.
- **Platform-native systems** — Material and HIG are design systems you consume. Extend them with your
  semantic layer rather than reimplementing their components.
- **Legacy migration** — wrap the old components in new ones with the same API, then replace
  implementations one at a time. A big-bang rewrite of a design system is a rewrite of the product.

## Where this bends

Assumes more than one surface consumes the tokens. On a single product they are overhead. `dtcg`

## Signals you got it wrong

- Components import colours directly from a palette.
- The system has a Figma library and no code package, or the reverse.
- Every team has a `Button2`.
- Nobody can say which version of the system the app is on.
