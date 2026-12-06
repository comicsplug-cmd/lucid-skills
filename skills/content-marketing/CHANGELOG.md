# Changelog — content-marketing

## [0.2.0] — 2026-12-06

### Added

Two more reference files, so no area is a single document any more:

  - `references/strategy/content-audit.md`
  - `references/distribution/repurposing-matrix.md`

### Changed

- `references/index.md` regenerated from the files on disk; counts and token estimates are
  measured, not asserted.
- `manifest.yaml` depth unchanged — two files per area still grades `partial`, and the
  declaration stays honest rather than flattering.

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (Content Marketing) — job-to-format mapping, cluster design, briefing discipline, cadence,
  distribution planning, quarterly audit.
- 3 reference file(s), ~2450 tokens total, lazy-loaded via `references/index.md`:
  `strategy/content-strategy.md`, `editorial/editorial-calendar.md`,
  `distribution/distribution-and-repurposing.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals, depth declaration.

### Notes

- Search requirements come from `seo-engineering`; this agent decides what is worth publishing and how
  it is distributed.
- Distribution is planned at brief time, not at publication. A piece with no distribution path is not
  finished.
- Bound by `standards/claims-and-disclosure.md`: no invented statistics, quotes, or case studies.
