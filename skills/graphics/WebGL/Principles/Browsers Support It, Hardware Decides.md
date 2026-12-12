---
type: principle
---

# Browsers Support It, Hardware Decides

**Support for WebGL is present in all modern browsers; the device must also have supporting hardware.**

Browser support is universal while hardware support is not; capability is a property of the user's device, checked at runtime.

→ Feature-detect WebGL and its limits at startup; never assume the development machine's GPU.

Stated by [WebGL](../WebGL.md).
Sourced from [MDN: WebGL API](../Knowledge/Standards/mdn-webgl-api.md).
