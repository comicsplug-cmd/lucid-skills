# Reference Index — Software Architecture

The index is `SKILL.md`. This file is the map. Nothing here is loaded automatically.

## Areas

| Area | Directory | Files | Status | Covers |
|---|---|---|---|---|
| decomposition | `references/decomposition/` | 0 | unbuilt | splitting a system, module vs service, cohesion and coupling |
| boundaries | `references/boundaries/` | 0 | unbuilt | where a seam belongs, boundary cost, team and change-frequency tests |
| contracts | `references/contracts/` | 0 | unbuilt | contract anatomy, versioning, compatibility, deprecation |
| quality-attributes | `references/quality-attributes/` | 0 | unbuilt | trade-off method, scenarios, measuring an attribute |
| decisions | `references/decisions/` | 0 | unbuilt | ADR format, when an ADR is warranted, superseding one |
| migration | `references/migration/` | 0 | unbuilt | expand-contract, strangler, parallel run, rollback |

Every area is **unbuilt**. Until one exists, the SKILL.md body carries the method and the agent must
say which claims are unverified rather than inventing detail.

## Why this agent can ship with no references

Its load-bearing content is definitional, not encyclopaedic: what a contract is, who owns it, when an
ADR is warranted, and how to sequence a migration. That fits in the index. The areas above are depth
for specific situations, not prerequisites for the common case.

## Adding an area

1. Create `references/<area>/` with at least one file.
2. Add the area to `depth:` in `manifest.yaml`.
3. Re-run `aiskill validate`.
