---
type: principle
---

# Flake

**A flake outside the repository cannot be fixed by editing the test.**

A shared runner or a third-party sandbox keeps flaking for reasons no local patch reaches, so quarantine becomes permanent.

→ Remove the test or pin the environment it depends on.

Stated by [Flaky](../Flaky.md).
