# Changelog — motion-graphics

## [0.2.0] — 2026-12-06

### Added

Two more reference files, so no area is a single document any more:

  - `references/story/loops-and-short-form.md`
  - `references/delivery/cutdowns-and-ratios.md`

### Changed

- `references/index.md` regenerated from the files on disk; counts and token estimates are
  measured, not asserted.
- `manifest.yaml` depth unchanged — two files per area still grades `partial`, and the
  declaration stays honest rather than flattering.

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (Motion Graphics and Animation) — beat structure, storyboard and animatic discipline,
  motion principles, cutdown and delivery rules.
- 3 reference file(s), ~2500 tokens total, lazy-loaded via `references/index.md`:
  `story/storyboard-and-animatic.md`, `motion/motion-principles.md`,
  `delivery/render-and-export.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals, depth declaration.

### Notes

- Live action belongs to `video-advertising`; static frames to `advertising-graphic-design`.
- Accessibility constraints (flash rate, captions, contrast) are enforced, not advisory.
- Delivery specifications are verified at export time; the tables here are working defaults.
