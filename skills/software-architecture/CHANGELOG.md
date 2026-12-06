# Changelog — software-architecture

## [0.2.0] — 2026-12-06

### Added

- Six reference areas, previously declared but empty. The agent could describe a contract; it had
  nothing to load when the task needed one.
  - `references/decomposition/service-splitting.md` — split drivers, monolith-first staging,
    bounded contexts, distributed-monolith smells.
  - `references/boundaries/where-boundaries-fall.md` — change-frequency test, ownership, shared
    surfaces, boundary smells, moving a boundary.
  - `references/contracts/contract-anatomy.md` — shape, guarantees, non-guarantees, owner; HTTP,
    event, and module examples; versioning; contract tests.
  - `references/quality-attributes/tradeoff-analysis.md` — attribute measures, scenario format,
    tactic costs, the trade-off table.
  - `references/decision-records/adr-practice.md` — ADR format, statuses, index, review.
  - `references/migration/expand-migrate-contract.md` — three-phase pattern, cutover checklist.
- `manifest.yaml` — `depth:` now declares six areas as `partial` instead of `{}`.

### Changed

- `references/index.md` — the area table said "unbuilt" and the area was named `decisions`; the
  directory is `decision-records`, matching `SKILL.md`. Both corrected.

### Notes

- This was the only agent in the set with zero reference files. `aiskill validate` passed it because
  `depth: {}` matched reality; the validator checks honesty, not sufficiency.
