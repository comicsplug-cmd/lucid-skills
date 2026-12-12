---
type: principle
---

# Map Failure Modes

**Non-zero exit codes map to the important failure modes.**

One code for every failure forces callers to parse messages to branch; mapped codes let scripts react without reading prose.

→ Assign a code per failure mode callers must distinguish, and document the map with the tool.

Stated by [Exit Codes](../Exit Codes.md).
Sourced from [CLI Guidelines (clig.dev)](../Knowledge/Practitioner/clig-guidelines.md).
