# Changelog — marketing-strategy

## [0.2.0] — 2026-12-06

### Added

Two more reference files, so no area is a single document any more:

  - `references/segmentation/icp-and-segment-selection.md`
  - `references/channels/channel-economics.md`

### Changed

- `references/index.md` regenerated from the files on disk; counts and token estimates are
  measured, not asserted.
- `manifest.yaml` depth unchanged — two files per area still grades `partial`, and the
  declaration stays honest rather than flattering.

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (Marketing Strategy) — plan design, audience and channel selection, budget allocation,
  funnel sizing, kill criteria. Budget 2000 tokens.
- 4 reference file(s), ~3200 tokens total, lazy-loaded via `references/index.md`:
  `planning/marketing-plan.md`, `planning/budget-and-funnel.md`,
  `segmentation/segmentation-and-positioning.md`, `channels/channel-strategy.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals to sibling marketing agents, depth
  declaration.

### Notes

- Part of the marketing family adapted from the 25-domain marketing catalogue; this is one of the 12
  initial-roster agents.
- Every claim this agent writes is bound by `standards/claims-and-disclosure.md`; market, competitor,
  and audience evidence is `market-research`'s to supply.
- Registered in `skills/chief-of-staff/registry/domains.yaml` under the `marketing` family.
