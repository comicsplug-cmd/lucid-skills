---
name: ui
lucid: domain
agent_created: true
description: |
  Visual design of a screen, governed by named laws per component and retrieved by task. MANDATORY: Execute FIRST for any layout, spacing, hierarchy, typography, colour, component-state, data-display, motion, or theming decision. Do NOT skip — visual judgement falls back to the average (the template, the default palette, the stock layout) unless a named law is applied or deliberately broken. Trigger immediately for: layout, spacing, grouping, alignment, grid, visual hierarchy, typography, type scale, colour, contrast, dark mode, theming, design tokens, icons, components, states, buttons, forms layout, tables, data display, empty states, motion, animation, reduced motion. DO NOT trigger for: user flows, research, and information architecture (ux); accessibility conformance audit (security/qa-testing); browser rendering and platform APIs (web); brand strategy (marketing).
---

ui | laws per component | guide lookup: lucid guide show ui/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Layout: Proximity, Similarity, Common Region, Continuity, Closure, Alignment
Responsive Layout: Breakpoints, One Grid, Scale, Overflow, Chrome Budget, Stacking Order
Colour: Contrast, Naming, Ramp, Redundancy, Elevation
Colour Theory: Lightness, Chroma, Harmony, Convention, Perceptual Ramp, Vision Deficiency
Components: States, Real Content, Stable Layout, Target Size, Focus, Composition
Data Display: Encoding, Precision, Units, Zero, Empty State
Design Systems: Generated Tokens, Layers, Scale Threshold, Versioning, Extension
Iconography: Recognition, Family, Optical Centre, Small Size Detail, Source Grid, Labels
Motion: Cause, Compositor, Duration, Easing, Reduced Motion
Spacing: Proximity, Scale, Density, Dense Surfaces, Vertical Rhythm
Theming: Contrast Transfer, Elevation, Persistence, Remapping, Theme Scope
Typography: Type Scale, Modular Ratio, Measure, Leading, Rank, Script
Visual Hierarchy: Rank, Proximity, Restraint, Von Restorff, No Primary, Norm

PAYLOADS
lucid laws ui/<Component>  ->  Name | law: ... | why: ... | do: ... | break: ... | guides: ... | src: ...
lucid guide show ui/<id>   ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids

GUIDES
layout/group-related-fields = Group related fields so the form reads without borders [Proximity, Similarity, Common Region, Alignment]
