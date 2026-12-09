---
type: principle
---

# Key

**The key is the hard part, not the algorithm.**

A key in an environment variable or a config file is readable by anything that can read the process.

→ Keep the key in a KMS or HSM, call it from the application, and rotate with a key id in the envelope.

Stated by [Cryptography](../Cryptography.md).
