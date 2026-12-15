---
name: ui
lucid: domain
agent_created: true
description: |
  Visual design of a screen, governed by named laws per component and retrieved by task. MANDATORY: Execute FIRST for any layout, spacing, hierarchy, typography, colour, component-state, data-display, motion, or theming decision. Do NOT skip — visual judgement falls back to the average (the template, the default palette, the stock layout) unless a named law is applied or deliberately broken.
  Trigger immediately for: layout, spacing, grouping, alignment, grid, visual hierarchy, typography, type scale, colour, contrast, dark mode, theming, design tokens, icons, components, states, buttons, forms layout, tables, data display, empty states, motion, animation, reduced motion.
  DO NOT trigger for: user flows, research, and information architecture (ux); accessibility conformance audit (security/qa-testing); browser rendering and platform APIs (web); brand strategy (marketing).
---

# UI

How a screen is composed. Every component carries named laws — the way Gestalt psychology
carries proximity, similarity, common region. The laws decide how you go about the work; the
guides show the procedure for a concrete job.

**Name the default, name its opposite, then move to the third answer that comes from a fact of
this case. Laws are applied by default; breaking one on purpose is a design decision — state
the reason.**

## Components and their laws

| Component | Laws |
|---|---|
| [Layout](components/Layout.md) | Proximity · Similarity · Common Region · Continuity · Closure · Alignment |
| Responsive Layout | Breakpoints · One Grid · Scale · Overflow · Chrome Budget · Stacking Order |
| Colour | Contrast · Naming · Ramp · Redundancy · Elevation |
| Colour Theory | Lightness · Chroma · Harmony · Convention · Perceptual Ramp · Vision Deficiency |
| Components | States · Real Content · Stable Layout · Target Size · Focus · Composition |
| Data Display | Encoding · Precision · Units · Zero · Empty State |
| Design Systems | Generated Tokens · Layers · Scale Threshold · Versioning · Extension |
| Iconography | Recognition · Family · Optical Centre · Small Size Detail · Source Grid · Labels |
| Motion | Cause · Compositor · Duration · Easing · Reduced Motion |
| Spacing | Proximity · Scale · Density · Dense Surfaces · Vertical Rhythm |
| Theming | Contrast Transfer · Elevation · Persistence · Remapping · Theme Scope |
| Typography | Type Scale · Modular Ratio · Measure · Leading · Rank · Script |
| Visual Hierarchy | Rank · Proximity · Restraint · Von Restorff · No Primary · Norm |

## How to use

1. **Name the component** the job belongs to ("group these form fields" → Layout; "the table
   has no empty state" → Data Display).
2. **Read its laws** — `lucid laws ui/Layout` — they decide how to go about the work.
3. **Search guides** — `lucid guide search "<2–5 word job>" --json` → `lucid guide show ui/<id>`.
4. **Apply the guide.** Its code is the reference; adapt it to the project's framework and
   tokens without dropping the law it encodes.
5. **Verify with the guide's checklist** before claiming done. If you broke a law on purpose,
   name the law and the reason from this case.
6. **No guide matches?** Apply the component's laws directly, say a guide is missing, never
   invent one.

## Guide index (pilot slice)

| Guide id | Job it answers | Laws |
|---|---|---|
| `layout/group-related-fields` | Make a form read as groups without adding borders | Proximity · Similarity · Common Region · Alignment |

A guide carries: `## When to use` · `## Do this` (steps + code) · `## Pitfalls` · `## Verify` ·
`## Sources`. If a guide shaped your work, mention its id in one line in the summary.
