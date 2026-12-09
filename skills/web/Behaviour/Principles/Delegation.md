---
type: principle
---

# Delegation

**Delegation depends on the ancestor outliving its children.**

It works on a container whose children come and go; where a framework owns that container and replaces it, a delegated handler fights the renderer.

→ Move the listener into the component lifecycle where the framework owns the DOM.

Stated by [Behaviour](../Behaviour.md).
