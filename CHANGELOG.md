# Changelog

Repository-level history. Per-skill history lives in each `skills/<name>/CHANGELOG.md`.

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [Semantic Versioning](https://semver.org/spec/v2.0.0.html)

## [0.2.1] — 2026-12-04

### Fixed

- **Plugin citations dangled.** The packaged plugin shipped skills that cited `standards/…` and
  `docs/…` at repository-root paths, which do not exist inside a plugin tree: 61 of 63 citations
  resolved to nothing. Fixed by shipping `standards/` and the three relevant docs inside the package
  and rewriting every citation to depth-relative form (`../../standards/…` from a `SKILL.md`,
  `../../../standards/…` from a nested reference). All 74 citations in the installed package now
  resolve.

### Added

- `scripts/package_plugin.py` — builds the plugin tree from the repository instead of copying it by
  hand: copies skills (excluding `tests/` and `__pycache__`), ships `standards/` and
  `platform-findings.md`, `skill-boundaries.md`, `usage-examples.md`, rewrites citations, and exits
  non-zero on any citation that still dangles. `--check-only` verifies without copying.
- Plugin `ai-engineering-skills` **v1.1.0**, installed: cached at
  `plugins/cache/workbuddy-plugins-local/ai-engineering-skills/1.1.0/`, recorded in
  `installed_plugins.json`, with `workbuddy-plugins-local` registered in `known_marketplaces.json`.
- Test suite now runs 9 stages (was 8) with the new packaging script's smoke test.

### Notes

- The plugin is a **build artifact**, not a mirror: it carries three files that differ from the
  repository (rewritten citations) and omits `tests/`. Re-run `scripts/package_plugin.py` after any
  skill change, then bump the plugin version and re-register.

## [0.2.0] — 2026-12-04

Migration to the **super-skill** architecture. One activation now loads an entire discipline, and
depth is organised per subdomain instead of per flat file.

### Changed

- **Framing.** The unit is the super-skill: `Rust Engineering`, `Android Engineering`, `Web
  Engineering`, `Backend Engineering`, `Database Engineering`, `DevOps Engineering`, `AI/ML
  Engineering`, `Cybersecurity`, `UI Design`, `UX Design`, `Product Design`, `Testing/QA`, `Code
  Review`, `Research/Verification`, `Technical Documentation`, plus the two meta-skills `Procedure
  Engineering` and `Branding`. Display names updated in frontmatter and titles.
- **References are per subdomain.** All 38 reference files moved from `references/<file>.md` to
  `references/<subdomain>/<file>.md` (25 subdomain directories). A flat file at the `references/`
  root is now a build failure, because the subdomain directory is what makes lazy loading selective.
- **`references/index.md` rewritten** for every skill as a subdomain map: directory, file count, and
  token cost per subdomain, then a per-file table.
- **New required section `## Subdomains Covered`** in all 17 `SKILL.md`, enumerating the discipline.
  Retained `## Areas of Expertise` from the template alongside it — the two answer different
  questions ("what does this skill think about" versus "what does it cover").
- **Staleness rule tightened from 365 to 90 days** (`scripts/check_sources.py`), per specification
  §5. Each `SKILL.md` now states the re-verification procedure inline.
- **Precedence reduced from seven levels to six.** Generic model knowledge is no longer a rank: it
  is the default when nothing above applies, which is why it never wins a conflict.
- **Boundary table rewritten to the specification's nine rows.** The previous build had eight
  specification rows plus one inferred ninth; the v2 table supplies nine directly, so the inference
  and its disclosure note are gone. Branding now appears as a *defers-to target* in three rows rather
  than as an owner row, which is the correct model: it owns the system, not the layout.
- **Branding coverage expanded** to strategy, naming, logo system, color system, typography,
  iconography, imagery, motion, tone of voice, accessibility, guidelines, and consistency
  enforcement.
- `scripts/check_sources.py` default threshold 90 days, warning at 60.

### Added

- `tests/validate_system.py` check `subdomains declared` — a skill with fewer than three declared
  subdomains fails.
- `tests/validate_system.py` check that no reference file sits at the `references/` root.
- `PROMPT.md` and `platform-adapter.md` at the repository root, so the repository carries the
  specification it implements.
- This file's 0.1.0 entry is retained below as the history of the flat structure.

### Notes

- No skill's technical content was reduced by the migration. Every reference file moved unchanged;
  the `SKILL.md` bodies gained the subdomain list and the 90-day rule and lost only redundant
  phrasing where the token budget required it.
- `scripts/gen_metadata.py` now records nested reference paths, and `validate_system.py` compares
  metadata against the recursive reference tree rather than a flat glob.

## [0.1.0] — 2026-12-03

### Added

- **Platform gate.** `docs/platform-findings.md` records capability discovery for WorkBuddy AI and
  selects **Native** mode. Six of seven capabilities verified; context limits recorded as UNKNOWN
  and enforced locally instead.
- **17 skills** across three families:
  - Engineering: `rust`, `android`, `web`, `backend`, `database`, `devops`, `ai-ml`, `cybersecurity`
  - Design/Product: `ui-design`, `ux-design`, `product-design`, `branding`
  - Quality/Operational: `procedure-engineering` (mandatory), `testing-qa`, `code-review`,
    `research-verification`, `technical-documentation`
- **`procedure-engineering`** with the 15-step workflow, the three-way planning approval gate, a
  persisted state file at `docs/execution/<task-id>.json`, and an HTML checklist renderer emitting
  the six fixed color-coded statuses.
- **`branding`** with `skills/branding/templates/tokens.schema.json`, a scaffolding script, a WCAG
  contrast checker that parses real token pairs, and voice/guidelines templates.
- **`standards/`** — seven cross-skill standards (code quality, security, accessibility, testing,
  documentation, research, definition of done) that skills cite instead of copying.
- **`docs/skill-boundaries.md`** — nine seam rules, the seven-level precedence order, and one
  worked example per boundary.
- **`docs/usage-examples.md`** — five compositions, each doubling as an integration test case.
- **Validation** — `tests/validate_system.py` (budget, required sections, link resolution,
  cross-skill duplication, registry drift, reference-index completeness) and `tests/run_all.py`
  (adds brand pipeline and renderer functional tests).

### Notes

- No skill is marked `completed-verified` without a passing check. See `docs/usage-examples.md`
  for the evidence attached to each integration case.
