# Changelog — market-research

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (Market and Competitor Research) — question framing, competitor set definition, primary-
  surface collection, confidence tiers, unknown handling.
- 3 reference file(s), ~2450 tokens total, lazy-loaded via `references/index.md`:
  `competitors/competitor-analysis.md`, `customers/customer-research.md`,
  `evidence/evidence-and-sourcing.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals, depth declaration.

### Notes

- Public sources only. This agent never claims access to private ad accounts or analytics; that is
  `marketing-analytics` and it requires authorisation.
- Bound by `standards/research.md` for the evidentiary bar and
  `standards/claims-and-disclosure.md` for what may be published.
- Source credibility for technical claims is `technical-research`'s; this agent supplies market
  evidence, not technical verification.
