# Changelog — seo-engineering

## [0.2.0] — 2026-12-06

### Added

Two more reference files, so no area is a single document any more:

  - `references/technical/migration-checklist.md`
  - `references/keywords/clustering-and-mapping.md`

### Changed

- `references/index.md` regenerated from the files on disk; counts and token estimates are
  measured, not asserted.
- `manifest.yaml` depth unchanged — two files per area still grades `partial`, and the
  declaration stays honest rather than flattering.

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (SEO Engineering) — problem classification (demand / relevance / technical / authority),
  query planning, page specification, migration discipline.
- 3 reference file(s), ~2500 tokens total, lazy-loaded via `references/index.md`:
  `technical/technical-audit.md`, `keywords/keyword-and-intent.md`,
  `onpage/on-page-and-linking.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals, depth declaration.

### Notes

- Specifies implementation; `web-engineering` builds it. Editorial production is
  `content-marketing`'s.
- Refuses cloaking, doorway pages, and link schemes. Titles and descriptions are bound by
  `standards/claims-and-disclosure.md`.
- Local SEO and app store optimisation are not built; they are flagged rather than improvised.
