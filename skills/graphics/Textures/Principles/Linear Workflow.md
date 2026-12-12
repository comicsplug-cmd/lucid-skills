---
type: principle
---

# Linear Workflow

**Lighting math happens in linear space; gamma encoding is for display only.**

Gamma correction is a nonlinear operation used to encode and decode luminance: encoding optimizes bits by exploiting the non-linear manner in which humans perceive light and color, so the encoded scale shows much more even steps in perceived brightness. Blending and lighting in the gamma-encoded values compounds the encoding twice and darkens wrongly.

→ Decode textures to linear on sample, light entirely in linear, and gamma-encode once at output.

Stated by [Textures](../Textures.md).
Sourced from [Wikipedia: Gamma Correction](../Knowledge/Practitioner/wikipedia-gamma-correction.md).
