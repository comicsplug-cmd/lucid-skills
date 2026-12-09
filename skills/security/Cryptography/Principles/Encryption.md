---
type: principle
---

# Encryption

**Encryption without authentication is mutable.**

An attacker can flip bits in the ciphertext and the application cannot tell.

→ Use an authenticated mode and verify the tag before releasing plaintext.

Stated by [Cryptography](../Cryptography.md).
