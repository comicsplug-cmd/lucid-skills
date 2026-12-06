# Changelog — paid-advertising

## [0.1.0] — 2026-12-06

### Added

- `SKILL.md` (Paid Advertising and Media Buying) — structure, pacing, bidding, test design, policy
  pre-checks, authorisation and read-back discipline.
- 4 reference file(s), ~3400 tokens total, lazy-loaded via `references/index.md`:
  `structure/account-structure.md`, `budget/budget-and-bidding.md`,
  `testing/creative-testing.md`, `policy/platform-policy.md`.
- `manifest.yaml` — routing triggers, required inputs, refusals, depth declaration.

### Notes

- Browsing access is not account access. This agent produces build sheets without an authorised
  integration, and changes an account only with explicit written approval and a spend cap.
- Every authorised change is verified by read-back; no change is reported as done from intent.
- Platform policy is checked live, not recalled. Policy facts are re-checked at 30 days.
