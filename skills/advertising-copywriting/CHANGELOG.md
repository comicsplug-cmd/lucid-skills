# Changelog — advertising-copywriting

## [0.2.0] — 2026-12-06

### Added

Two more reference files, so no area is a single document any more:

  - `references/formats/landing-page-copy.md`
  - `references/testing/variant-matrix.md`

### Changed

- `references/index.md` regenerated from the files on disk; counts and token estimates are
  measured, not asserted.
- `manifest.yaml` depth unchanged — two files per area still grades `partial`, and the
  declaration stays honest rather than flattering.

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (Advertising Copywriting) — direct-response structure, hooks, offer framing, format
  constraints, variant design, claim discipline.
- 3 reference file(s), ~2550 tokens total, lazy-loaded via `references/index.md`:
  `direct-response/direct-response-copy.md`, `formats/ad-formats.md`,
  `testing/message-testing.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals, depth declaration.

### Notes

- Every claim carries its source in the working document; an empty source means the line does not ship.
- Character limits and truncation behaviour are checked at build time and dated, not recalled.
- Refuses fabricated testimonials, fake urgency, and unsubstantiated superlatives.
