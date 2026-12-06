# Changelog — marketing-analytics

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (Marketing Analytics and Attribution) — measurement plans, event taxonomy, UTM conventions,
  attribution selection, incrementality design, reconciliation and reporting.
- 3 reference file(s), ~2600 tokens total, lazy-loaded via `references/index.md`:
  `measurement/measurement-plan.md`, `attribution/attribution-and-incrementality.md`,
  `reporting/reporting-and-diagnostics.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals, depth declaration.

### Notes

- Attribution is labelled with its model and bias; causal claims require a holdout, geo test, or spend
  step. No causal claim from an observational comparison.
- Reports reconcile platform, analytics, and CRM numbers, and state the gap rather than averaging it.
- Tracking implementation is `web-engineering`'s; pipelines are `database-engineering`'s.
