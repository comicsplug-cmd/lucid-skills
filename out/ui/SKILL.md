---
name: ui
lucid: domain
agent_created: true
description: |
  Visual design of screens: hierarchy, typography and type scale, colour and contrast, spacing, grid and responsive layout, components and their states, iconography, data display, motion, theming and design tokens. MANDATORY: consult before choosing how a screen looks — palette, ramp, measure, leading, spacing scale, breakpoints, elevation, icon family, chart encoding or dark theme. Trigger immediately for: contrast ratios and WCAG use of colour, perceptual ramps and oklch, target sizes and focus indicators, design tokens and theming, empty states, charts and axes, modular type scales, line length and line height, Gestalt grouping, grid and overflow, z-index stacking, animation duration and easing, reduced motion, design-system governance and versioning. DO NOT trigger for: user flows and research (ux), browser implementation details such as hydration, service workers or Core Web Vitals mechanics (web), API contracts (backend), native mobile patterns (ios/android).
---

ui | laws per component | guide lookup: lucid guide show ui/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Colour: Contrast, Naming, Ramp, Redundancy, Elevation
Colour Theory: Lightness, Chroma, Harmony, Convention, Perceptual Ramp, Vision Deficiency
Components: States, Real Content, Stable Layout, Target Size, Focus, Composition
Data Display: Encoding, Precision, Units, Zero, Empty State
Design Systems: Generated Tokens, Layers, Scale Threshold, Versioning, Extension
Iconography: Recognition, Family, Optical Centre, Small Size Detail, Source Grid, Labels
Layout: Proximity, Similarity, Common Region, Continuity, Closure, Alignment
Responsive Layout: Breakpoints, One Grid, Scale, Overflow, Chrome Budget, Stacking Order
Motion: Cause, Compositor, Duration, Easing, Reduced Motion
Spacing: Proximity, Scale, Density, Dense Surfaces, Vertical Rhythm
Theming: Contrast Transfer, Elevation, Persistence, Remapping, Theme Scope
Typography: Type Scale, Modular Ratio, Measure, Leading, Rank, Script
Visual Hierarchy: Rank, Proximity, Restraint, Von Restorff, No Primary, Norm

GUIDES
colour/accessible-palette = Build a palette on contrast, names and redundant cues
colour-theory/perceptual-ramps = Step ramps perceptually and spend chroma on emphasis
components/states-real-content = Design every state with real content and visible focus
data-display/choose-the-encoding = Choose the encoding by the comparison it must answer
design-systems/tokens-and-governance = Generate tokens, layer by change rate, version and govern
iconography/consistent-family = Draw one icon family on a grid with labels
layout/group-and-align = Group with proximity, similarity and regions on one axis
responsive-layout/one-grid-fluid-scale = One grid, fluid scale, designed overflow and layers
motion/purposeful-and-cheap = Animate with cause, on the compositor, briefly
spacing/scale-and-rhythm = Tokenise spacing and keep the vertical rhythm
theming/remap-tokens = Theme by remapping tokens and re-verifying contrast
typography/scale-measure-leading = Set a modular type scale with measure and leading
visual-hierarchy/rank-by-weight = Rank by weight and restraint, break the norm once

PAYLOADS
lucid laws ui/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show ui/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
