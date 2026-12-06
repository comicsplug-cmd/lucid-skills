# Changelog — advertising-graphic-design

## [0.2.0] — 2026-12-06

### Added

Two more reference files, so no area is a single document any more:

  - `references/composition/small-format-legibility.md`
  - `references/placement-specs/safe-areas-and-localisation.md`

### Changed

- `references/index.md` regenerated from the files on disk; counts and token estimates are
  measured, not asserted.
- `manifest.yaml` depth unchanged — two files per area still grades `partial`, and the
  declaration stays honest rather than flattering.

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (Advertising Graphic Design) — hierarchy, composition by ratio, type and contrast,
  placement adaptation, production and handoff.
- 3 reference file(s), ~2550 tokens total, lazy-loaded via `references/index.md`:
  `composition/composition-and-hierarchy.md`, `placement-specs/placement-specs.md`,
  `production/production-and-handoff.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals, depth declaration.

### Notes

- Product interface design stays with `ui-design`; this agent uses the token system, not the component
  library.
- Placement specifications are fetched at build time and dated. The table in `placement-specs/` is a
  default, not an authority.
- Refuses logo distortion, fabricated certification badges, and unlicensed assets.
