---
type: principle
---

# Secret

**A secret in the APK is a published secret.**

Anything shipped in resources or BuildConfig is readable by unzipping the app, whatever the obfuscation.

→ Generate keys on-device in the Keystore as non-exportable, and keep only public identifiers in the binary.

Stated by [App Security](../App Security.md).
