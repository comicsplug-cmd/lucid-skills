---
type: component
domain: ui
---

# Theming

## Principles (5)

- [Contrast Transfer](Principles/Contrast Transfer.md)
- [Elevation](Principles/Elevation.md)
- [Persistence](Principles/Persistence.md)
- [Remapping](Principles/Remapping.md)
- [Theme Scope](Principles/Theme Scope.md)

## Knowledge

### Standards

- [Design Tokens Format Module](Knowledge/Standards/dtcg.md)
- [Material Design 3](Knowledge/Standards/material.md)

### Practitioner

- [Josh W. Comeau](Knowledge/Practitioner/joshwcomeau.md)
- [Worked example: primitives and semantics for two themes](Knowledge/Practitioner/example-theme-tokens.md)

## Where this bends

The theme changes the type or the spacing, not only the colour — semantic tokens cover hue and leave the layout diverging per theme.

→ [Josh W. Comeau](Knowledge/Practitioner/joshwcomeau.md)

## Support

`prefers-color-scheme` and the `color-scheme` property are the platform
mechanism; design tokens are the app mechanism (see the Design Tokens Format
Module note). Neither guarantees contrast: the ratio is a property of each
resolved pair, so measure every pair in every theme rather than trusting
inheritance.

