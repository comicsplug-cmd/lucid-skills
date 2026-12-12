---
type: principle
---

# Perceptual Ramp

**Ramps stepped in a perceptually uniform space step evenly to the eye; HSL steps do not.**

The L in oklch() is the perceived lightness — the brightness we visually perceive — while the L in hsl() represents lightness as compared to other colours. Equal numeric steps in HSL land as unequal perceived jumps, so ramps built there bulge and pinch where nobody intended emphasis.

→ Step ramps in OKLCH lightness and check the perceived jumps, not the numeric ones.

Stated by [Colour Theory](../Colour Theory.md).
Sourced from [MDN: oklch()](../Knowledge/Standards/mdn-oklch.md).
