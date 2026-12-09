---
type: principle
---

# Reader Value

**A value lives where its reader can reach it.**

A cookie travels with the request; localStorage is invisible to the server, so a value the server needs cannot live there without a round trip.

→ Choose the store by who reads it rather than by which API is simplest.

Stated by [Storage](../Storage.md).
