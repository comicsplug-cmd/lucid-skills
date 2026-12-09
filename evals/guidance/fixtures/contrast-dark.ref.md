# Calibration: a good answer

A pair of colours that clears 4.5:1 in light mode does not automatically clear
it in dark mode — contrast does not transfer between themes. Measure every
foreground/background pair in each theme independently.

- Put the hue in a primitive and the role in a semantic token, so a component
  asks for "body text" rather than a hex value.
- Rebuild the elevation scale for dark surfaces by lightness instead of reusing
  the light shadows.
- Default to the system scheme and persist an explicit choice.

Guidance: `ui/Theming`.
