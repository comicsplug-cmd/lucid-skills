# Changelog — video-advertising

## [0.2.0] — 2026-12-06

### Added

Two more reference files, so no area is a single document any more:

  - `references/concept/testimonial-and-demo.md`
  - `references/post/sound-and-colour.md`

### Changed

- `references/index.md` regenerated from the files on disk; counts and token estimates are
  measured, not asserted.
- `manifest.yaml` depth unchanged — two files per area still grades `partial`, and the
  declaration stays honest rather than flattering.

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (Video Advertising and Production) — treatment, script forms, coverage planning, on-set
  direction, edit structure, cutdowns, delivery.
- 3 reference file(s), ~2600 tokens total, lazy-loaded via `references/index.md`:
  `concept/treatment-and-script.md`, `production/production-planning.md`,
  `post/edit-and-delivery.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals, depth declaration.

### Notes

- Refuses scripted testimonials, staged customer quotes, and demos of capabilities that do not exist.
- Animation is `motion-graphics`'s; static end cards are `advertising-graphic-design`'s.
- Delivery specifications are verified at export time; the tables here are working defaults.
