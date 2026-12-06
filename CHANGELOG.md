# Changelog

Repository-level history. Per-skill history lives in each `skills/<name>/CHANGELOG.md`.

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [Semantic Versioning](https://semver.org/spec/v2.0.0.html)

## [1.3.0] — 2026-12-06

The release that actually installs. 1.2.0 was correct content in a package the client refused.

### Fixed

- **The plugin manifest was rejected by the client's own validator.** `plugin.json` carried
  top-level `category` and `skills`; the client allows only `$schema`, `name`, `version`,
  `description`, `author`, `homepage`, `repository`, `license`, `keywords`, `extensions`
  (`plugin_common.MANIFEST_KEYS`). An invalid package cannot be installed, so the app kept
  serving whatever was already in its skills directory — which is why the 1.2.0 update
  appeared to do nothing. Skills are discovered by walking `skills/`; declaring them was
  never needed and actively broke the install.
- **`name` is now derived from the build directory** so it can never disagree with it. The
  client requires the two to match, and a rename would otherwise produce a silently
  uninstallable package.
- **The icon is shipped again.** `ai.workbuddy/assets/icon.svg` is generated from
  `tools/aiskill/assets/icon.svg`; the template had stopped producing it, and the client
  warns (and the market shows a blank tile) without it.
- **Install registry reconciled.** `installed_plugins.json` still pointed at
  `ai-engineering-skills` 1.0.2 while `settings.json` enabled `lucid-skills` — an enabled
  plugin with no install record, next to a record for a plugin that no longer existed.

### Changed

- `package_plugin.py` writes the manifest and icon instead of assuming them, and reports
  skills as discoverable rather than declared.

### Verified

- `validate_plugin.py` → `✅ Plugin "lucid-skills" is valid.` with no warnings.
- `register_plugin.py` → registered in `workbuddy-plugins-local` at 1.3.0.
- All five detected harnesses carry the 12 marketing agents (12/12 each): `workbuddy`,
  `codex`, `claude`, `agents`, `hermes`.

## [1.2.0] — 2026-12-06

References are no longer one file per area, and there is a one-command install.

### Added

- **`install.sh`** — fetch, detect, install. Works piped from `raw.githubusercontent` (clones to
  `$LUCID_HOME`) or from inside a checkout (uses that tree). Installs the orchestrator first, then
  `current-affairs`, then the agents. `--platform`, `--dir`, `--force`, `--dry-run`, `--ref`, `--home`.
  Refuses to update a dirty checkout rather than resetting someone's work. Verified: 30 skills plus
  `standards/` and `docs/` land, citations rewritten, no dangling targets.
- **Six reference areas for `software-architecture`** — decomposition, boundaries, contracts, quality
  attributes, decision records, migration. It was the only agent in the set with zero reference files;
  `aiskill validate` passed it because `depth: {}` matched an empty directory. Honesty, not sufficiency.
- **Twenty-four new marketing reference files**, two per agent: ICP and segment selection, channel
  economics, ad-library audit, market sizing, category design, consistency audit, migration checklist,
  clustering and mapping, content audit, repurposing matrix, audiences and exclusions, test readout,
  landing page copy, variant matrix, small-format legibility, safe areas and localisation, loops and
  short form, cutdowns and ratios, testimonial and demo, sound and colour, adaptation matrix, response
  playbook, event taxonomy, holdout design.
- Marketing references now run 5–6 files and ~2,900–3,900 words per agent, up from 3 files and
  ~1,900–2,500.

### Changed

- `references/index.md` for every marketing agent regenerated from the files on disk, with section-level
  summaries and measured token estimates. Counts can no longer claim a file that does not exist.
- `README.md` status now reports reference depth per group rather than a single claim.

### Verified

- `aiskill validate` — 30 skills, 0 errors. `tests/run_all.py` — all stages passed.
- `install.sh --dir /tmp/...` — 30 skills, `standards/`, `docs/`, citations rewritten to depth-relative
  form.

### Notes

- Depth declarations are unchanged at `partial`. Two files per area is still `partial` under the
  validator's grading; inflating the label to `full` would be the exact dishonesty the field exists to
  prevent.
- Eleven engineering and design agents remain at one file per area. That is the next pass, and the
  README says so rather than implying completeness.

## [1.1.0] — 2026-12-06

The repository is renamed, and gains a marketing family built to the same architecture as the
engineering set.

### Changed

- **Repository renamed `ai-engineering-skills` → `lucid-skills`.** GitHub redirects the old URL, but
  every internal reference now points at the new one: `README.md`, the plugin template's `name`,
  `homepage`, and `repository`, and `tools/aiskill/register.py`'s `PLUGIN` constant. The packaged plugin
  is now `lucid-skills` v1.1.0.
- **`restructure/v2` merged to `main`.** Seven commits of work — the orchestrator, the paged-knowledge
  model, the packaging fix, and the measured budget — had been sitting on a branch while `main` still
  described the v1 skill set. `main` is now the working tree that actually runs.
- **`docs/usage-examples.md` rewritten.** It still described `procedure-engineering` and `branding`,
  which no longer exist. Six current compositions replace it, including a marketing launch and a
  tracking diagnosis.

### Added

- **Twelve marketing agents**, adapted from the 25-domain marketing catalogue at its recommended
  initial roster: `marketing-strategy`, `market-research`, `brand-strategy`, `seo-engineering`,
  `content-marketing`, `paid-advertising`, `advertising-copywriting`, `advertising-graphic-design`,
  `motion-graphics`, `video-advertising`, `social-media-marketing`, `marketing-analytics`.
- **`standards/claims-and-disclosure.md`** — substantiation, testimonial and disclosure rules, regulated
  categories, IP and likeness, audience data, platform policy as a live dependency, measurement
  honesty, and the claim register. This is the first standard that can stop work: an unsupported claim
  is refused, not softened.
- **Marketing seams in `docs/skill-boundaries.md`**, with three explicit rules where both sides are
  domain experts: SEO vs content on what a page says; analytics vs paid on which number is published;
  copy vs video on the script.
- 84 new files: per agent a `SKILL.md` index under the 2,000-token budget, a `manifest.yaml` with
  triggers, required inputs, refusals, and depth, three reference areas with an index, and a
  `CHANGELOG.md`.

### Verified

- `aiskill validate` — 30 skills, all structural checks pass, 6 budget warnings (existing files near
  2,000 tokens).
- `aiskill deps` — every `refuses:` and `contracts_with:` entry resolves to a real agent; no self-loops.
- `aiskill registry` — regenerated at 30 agents.
- `tests/run_all.py` — every stage green, including the measured-budget test and the render smoke test.

### Notes

- Depth is declared honestly: each marketing agent has one reference file per subdomain (grade
  `partial`), not five (`full`). CoS routes on the declared depth, so a thin agent is routed as thin.
- Not built, and named as unbuilt in the relevant manifests: local SEO, ASO, affiliate marketing,
  influencer contracting, marketing automation engineering, sales enablement, reputation management,
  PR and crisis communications.
- Browsing is not account access: `paid-advertising` produces build sheets without an authorised
  integration, and changes an account only with written approval, a spend cap, and a read-back.

## [1.0.2] — 2026-12-06

The budget is now measured, and the built plugin is actually registered and loadable.

### Fixed

- **Token budget was an assertion, not a measurement.** v1 counted words and called them tokens;
  v2 counted `chars/4` and believed it. Measured against `cl100k_base`, `chars/4` over-estimates by
  5.8–16.7% on every `SKILL.md` (real ratio 4.23–4.67 chars/token), which is what made five files
  look over 2000 when none were. The budget is back to the specified **2000 measured tokens** —
  largest file is 1862, with ~7% headroom. `tiktoken` is used when present; otherwise a `chars/4.3`
  fallback is labelled `estimated` and an over-budget result is a **warning, not an error**, because
  a hard gate on an unmeasured number is a claim nobody checked.
- **The built plugin declared no skills.** Its manifest had display metadata but no `skills` field,
  so a registered plugin would have loaded zero skills. `skills` and `category: skill` are now
  generated from the files on disk by the packager, from a repo-side template — a rebuild cannot
  silently drop them again.
- **Registration was guessed at.** A platform scan found the real mechanism: a `directory`-type
  entry in `known_marketplaces.json` (same shape as `workbuddy-builtin`), with `manifestName` equal
  to the marketplace's own `marketplace.json` `name`, plus an `enabledPlugins` key of the form
  `plugin@marketplace` in `settings.json`. `tools/aiskill/register.py` now does both idempotently,
  with backups, and refuses to register a plugin whose manifests do not agree.

### Added

- `tools/aiskill/tests/test_budget.py` — measures every `SKILL.md` against the real tokenizer,
  asserts headroom for tokenizer variance, and pins the fallback's error band so it cannot drift.
  Skips loudly without a tokenizer rather than passing quietly. Wired into `tests/run_all.py`.

## [1.0.1] — 2026-12-06

Correctness pass over citations, the budget, and the packaging path. Everything here was found by
verifying the installed artifact rather than the repository — which is where the previous
generation of this bug hid.

### Fixed

- **Citations resolve or the build fails.** The validator only understood one resolution base, so it
  both rejected correct citations and ignored `../`-prefixed ones entirely. A citation may be written
  against the file's directory, the skill root, or the bundle root; the check is now reachability
  across all three, plus a single-base rule for explicit `../` paths. It also covers `.py`/`.sh`/`.json`,
  which is how stale `tests/validate_system.py` and `scripts/check_source.py` pointers survived in
  live docs. 59 dead citations fixed; 3 more found by the widened check.
- **`install` ships what skills cite.** It copied only `skills/`, so all 37 `standards/*.md`
  citations died the moment a skill left the repository. `standards/` and the cited `docs/` files now
  land beside the skills dir, citations are rewritten to depth-relative form, and a citation that
  still misses makes the install exit non-zero.
- **`package_plugin.py`** — `ROOT` resolved to `tools/` after the script moved out of `scripts/`, so
  it never copied anything; `--check-only` wrote to the target it was supposed to be inspecting; and
  `tools/` was never refreshed, leaving the packaged CLI older than the repo it came from. All three
  fixed, and the packager now refuses to run against a bad `ROOT`.
- **`ui-design` scaffold** — templates live under `templates/brand/`, but both the script and its
  test looked at `templates/`, so the scaffold silently emitted `tokens.json` with no
  `guidelines.md`/`voice.md` and 14 of its 33 tests failed. The reference claim that the contrast
  formula is "pinned by tests" was false until this was fixed.
- **Migrated indexes pointed one level too deep** — `language-engineering`'s rust `index.md`/`README.md`
  and `ui-design`'s `brand/` index kept their pre-migration `references/<area>/` prefixes. 37 paths
  rebased.
- **`aiskill render`** emitted a dangling ` · ` at the start of the meta line whenever a project had
  no `objective` recorded.

### Changed

- **Budget is one number in one place:** 2400 tokens, estimated as characters ÷ 4. v1 documented
  "2,000 tokens" while counting *words*, so its real ceiling sat ~25% above the advertised figure.
  Every live doc now states the same number and unit. Five `SKILL.md` files sit between 2038 and
  2122, so tightening the gate to 2000 would require trimming them — left as a decision, not done
  silently.
- **The checklist suite tests the current CLI.** The old 29 tests drove `scripts/state.py` and
  `scripts/render_checklist.py` over a per-task JSON store that no longer exists; nothing ran them, so
  they rotted unnoticed. Replaced with 19 tests against `aiskill state`/`render` over `COS.md`, and
  wired into `tests/run_all.py` so they cannot rot again.

## [1.0.0] — 2026-12-06

Restructured from a flat collection of 17 knowledge skills into three roles: an orchestrator, 16
domain agents, and a currency maintainer. This is a breaking change to the layout and to the
contract between a skill and its caller.

### Added

- **`chief-of-staff`** — orchestrator. `SKILL.md` (role, firewall, load discipline), `AGENTS.md`
  (charter, approval gates, failure semantics, degraded mode), 7 protocols
  (`00-intake` … `06-completion`), 3 templates (`cos.md`, `assignment.md`, `report.md`),
  `registry/domains.yaml`, `wiki/lessons.md`.
- **`current-affairs`** — knowledge currency. Proposes changes to `references/`; the owning agent's
  verdict is the only thing that accepts one. 3 procedures (`sweep`, `propose`, `escalate`) and a
  source registry.
- **`software-architecture`** — new agent. Owns decomposition, boundaries, and interface contracts;
  supplies the contract table CoS coordinates around.
- **`language-engineering`** — replaces the single-language `rust` skill. One discipline, per-language
  substrates under `references/languages/<lang>/`. Adding a language is now a directory, not an agent.
- **`tools/aiskill`** — the execution layer: `detect`, `install`, `doctor`, `validate`, `registry`,
  `budget`, `stale`, `deps`, `state`, `render`. Stdlib-only with a bundled YAML subset parser.
- **Platform verification before install.** `aiskill detect` scans for nine known harnesses and
  reports which have a readable `skills/` directory. `aiskill install --platform <id>` copies
  `chief-of-staff` first, then `current-affairs`, then the agents — installing into a harness that
  cannot read `SKILL.md` directories fails silently, and installing agents before the orchestrator
  leaves the registry pointing at nothing.
- **`COS.md`** — one file per project holding the brief, checklist, contract table, decision log, and
  resume point. Seven statuses including `cancelled`; renderer produces an HTML dashboard.
- **Permission gate** for summoning. Three modes — `spawn`, `handoff`, `inline` — recorded by
  `aiskill doctor --set-mode` and per project in `COS.md` `## Permissions`. `inline` breaks the
  firewall by design, so tasks executed that way are forced to `completed-pending` and require peer
  review. CoS never degrades silently.
- **`manifest.yaml`** per agent — routing data (`triggers`, `substrates`, `accepts`, `depth`,
  `refuses`), replacing the v1 `metadata.yaml` and central `registry.yaml`.

### Changed

- Token budget restated as **2400** in `chars/4` units, equivalent to the v1 counter's 2000. The unit
  is now stated because an unstated unit is not a budget.
- `branding` dissolved into `ui-design/references/brand/` — it was a reference area, not a discipline.
- `product-design` → `product-management`; `ai-ml` → `ai-engineering`; `testing-qa` →
  `qa-testing-engineering`; `research-verification` → `technical-research`; and 7 others gained
  `-engineering` suffixes. All `id`, `name`, and cross-references rewritten.
- `docs/skill-boundaries.md` rewritten: the manifests are authoritative, the document is the
  human-readable view. 15 mutual seams documented.
- `templates/SKILL.template.md` rewritten for the new sections (`Scope`, `Refuses`, `depth`).

### Removed

- **`procedure-engineering`** as a skill. Its workflow became CoS's protocols, its state file became
  `COS.md`, its renderer became `aiskill render`.
- `registry.yaml` (root) — replaced by generated `registry/domains.yaml`.
- `metadata.yaml` per skill — replaced by `manifest.yaml`.
- v1 `tests/validate_system.py`, `test_integration.py`, `run_all.py`, and `tools/state.py`,
  `render.py`, `check_sources.py`, `gen_metadata.py` — archived under `docs/archive/`.

### Fixed

- The v1 install path (`~/.workbuddy-ai/skills/`) did not exist on a current WorkBuddy install, which
  read `~/.workbuddy/skills/`. Following the old README was a silent no-op. Corrected in `README.md`.

### Notes

Architecture is settled; depth is not. Only `language-engineering` carries full references (rust, 9
files). 14 domains are index-complete with 1–3 reference files per area, and `manifest.yaml` declares
that honestly so CoS routes to a thin agent as thin. See `PLAN.md` for the open Phase 0 question —
whether the harness can spawn subagents — which selects the concurrency model.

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
