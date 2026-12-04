# Platform Findings

**Gate:** Section 0 of the build specification. No architecture decision in this repository
was made before this file was written.

- **Platform:** WorkBuddy AI (desktop harness, `win32`, shell: bash)
- **Investigated:** 2026-12-03
- **Selected mode:** **Native** — the platform has a first-class `SKILL.md` mechanism, so the
  full modular structure is used rather than a flat rules file or a single compressed prompt.
- **Specification revision:** v2 (super-skills). The gate below was run against v1 and re-confirmed
  unchanged under v2 — the capability facts did not change, only the architecture built on them.
  See §0.5 for what v2 changed.

## 0.1 Capability Discovery

| Capability | Status | Evidence |
|---|---|---|
| Skill discovery mechanism | **SUPPORTED** | Skills are discovered from directory trees containing `SKILL.md`. User scope: `~/.workbuddy-ai/skills/<name>/SKILL.md` (30 skill directories present at time of check, e.g. `code-intel`, `security-threat-model`). Project scope: `.workbuddy-ai/skills/<name>/` under the working directory. Plugin scopes also contribute skills: `~/.workbuddy-ai/plugins/cache/{workbuddy-builtin,codebuddy-plugins-official,cb_teams_marketplace}/…/skills/`. |
| Frontmatter contract | **SUPPORTED** | Observed fields: `name`, `description` (required), plus optional `description_en`, `description_zh`, `agent_created`. Confirmed in `~/.workbuddy-ai/skills/code-intel/SKILL.md` and in the built-in `skill-creator/SKILL.md`, which mandates `agent_created: true` for agent-authored skills. |
| Multi-skill activation | **SUPPORTED (additive, not merged)** | The skill loader activates **one skill per invocation** and appends its body to the running context; several skills may be activated in sequence in one session. There is no platform-level merge or conflict resolution, so precedence between simultaneously active skills **must be declared by the skills themselves**. This repository therefore ships an explicit precedence order (`docs/skill-boundaries.md` §2). |
| Nested reference loading | **SUPPORTED (lazy)** | Only `name` + `description` are always resident for every installed skill. A skill's `SKILL.md` body enters context on activation. Files under `references/` are **not** auto-injected; the agent reads them on demand. Confirmed by the three-level progressive-disclosure model documented in the built-in `skill-creator` skill and by direct observation of the injected skill inventory (metadata only). |
| Script execution | **SUPPORTED (sandboxed by default)** | `Bash` and `PowerShell` tools execute bundled scripts. Execution is sandboxed; escaping the sandbox requires an explicit, user-approved escalation. Verified in this environment: `python --version` → 3.13.14, `pyyaml` 6.0.3 available. |
| Context limits | **UNKNOWN** | No published per-skill or per-activation token ceiling was found in the public docs (`/docs/workbuddy/Overview`, `/docs/workbuddy/From-Beginner-to-Expert-Guide/Function-Description/Skills` — the latter documents install/enable/scope only, not authoring limits). **Treated as unsupported/undefined**; this repository self-imposes the specification's 2,000-token `SKILL.md` budget and enforces it in `tests/validate_system.py`. |
| UI rendering surface | **SUPPORTED** | Two surfaces exist: (1) inline widget rendering of HTML/SVG fragments, (2) file preview panel for local `.html` files. This satisfies the checklist-renderer requirement — no fallback-to-local-file path is needed, though the renderer still writes a real `.html` artifact so progress survives across sessions. |

### Unsupported / unavailable

| Capability | Status | Consequence |
|---|---|---|
| Declarative skill-level token budgeting by the platform | **UNKNOWN → treated unsupported** | Budget is enforced by repository tests, not the platform. |
| Automatic dependency/ordering resolution between skills | **NOT SUPPORTED** | Dependencies are documented in each `metadata.yaml` (`requires`, `defers_to`) and resolved by instruction, not by the runtime. |
| Auto-refresh of reference sources | **NOT SUPPORTED** | Maintenance is a manual, script-assisted procedure (`docs/skill-boundaries.md` §5, `scripts/check_sources.py`). |

## 0.2 Mode Selection

| Mode | Condition | Applies? |
|---|---|---|
| Native | Platform has `SKILL.md`-like mechanism | **YES — selected** |
| Rules | Platform has only a rules/instructions file | No |
| Prompt | No persistent mechanism | No |

**Architecture:** full modular structure — per-skill `SKILL.md` under budget, `references/` for
lazy detail, `scripts/` for deterministic operations, `standards/` for cross-skill content,
`registry.yaml` as the machine-readable index.

## 0.3 Loader quirk: backticks in `SKILL.md` are shell-expanded

**Discovered:** 2026-12-03, by installing a skill and reading back its loaded body.

**Observed.** A `SKILL.md` containing the inline code span `` `select!` `` loaded successfully but
arrived **corrupted**: the prose between that span and the next backtick was replaced with shell
error output (`arm: command not found`, `5.: command not found`). The loader expands backtick spans
in `SKILL.md` as command substitutions while assembling the body, so shell-special characters inside
a span are executed.

**Evidence.** The corrupted body is reproducible: invoke the skill and compare against the file on
disk. After removing the backticks around `select!`, the same skill loaded intact.

**Rules that follow**

1. No `!`, `$`, or `\` inside an inline code span in `SKILL.md`. Write the identifier without
   backticks, or rephrase.
2. `references/` is **not** affected — those files are read directly rather than assembled by the
   loader, so `$1` and `query!` there stay accurate and are left alone.
3. `tests/validate_system.py` enforces rule 1 as a build failure (`SKILL.md inline code is
   shell-safe`). Without it this defect is invisible: the skill loads, so nothing looks broken.

This is the strongest argument in this repository for verifying loaded output rather than trusting a
successful load.

## 0.4 Consequences for This Build

1. **Discovery is directory-based**, so every skill must be a self-contained folder whose
   directory name matches its frontmatter `name`. Enforced by tests.
2. **Activation is explicit and additive**, so each `SKILL.md` must open with activation
   triggers *and* non-triggers. A skill that fires when it should not pollutes context
   permanently for the rest of the session.
3. **References are lazy**, so `references/index.md` is mandatory: it is the only map the agent
   has to decide what to load. It must carry token estimates.
4. **No platform conflict resolution**, so precedence is documented per skill and centrally.
5. **HTML surface exists**, so the Procedure Engineering checklist renders in-conversation and
   as a persisted artifact — both, not either.
6. **Budget is self-imposed**, so it is verified by a test that fails the build, not by
   convention.

## Sources

| Claim | Source | Checked |
|---|---|---|
| Skills install to a user config directory (all projects) or a project skills directory (project-only); enable/disable without uninstall; upload performs a security check | https://www.workbuddy.ai/docs/workbuddy/From-Beginner-to-Expert-Guide/Function-Description/Skills | 2026-12-03 |
| Overview page contains no skill authoring mechanics | https://www.workbuddy.ai/docs/workbuddy/Overview | 2026-12-03 |
| Three-level progressive disclosure; `agent_created: true`; `scripts/` `references/` `assets/` layout | Built-in skill `skill-creator`, `SKILL.md` (local: `C:\Program Files\WorkBuddyAI\resources\app.asar.unpacked\resources\plugins\workbuddy-builtin\skills\skill-creator\SKILL.md`) | 2026-12-03 |
| Directory-based discovery, frontmatter fields in practice | Local filesystem: `~/.workbuddy-ai/skills/*/SKILL.md`, `~/.workbuddy-ai/plugins/cache/*` | 2026-12-03 |
| Sandboxed script execution; Python 3.13.14 + PyYAML 6.0.3 | Direct execution in this environment | 2026-12-03 |

## 0.5 What the v2 specification changed, and what the platform supports

The v2 revision reframed the unit of work from a *domain skill* to a **super-skill**: one activation
covers an entire discipline, with depth split per subdomain. Four consequences, each checked against
the capability table above.

| v2 requirement | Platform support | How this repository satisfies it |
|---|---|---|
| One activation = whole discipline | **SUPPORTED** — a `SKILL.md` body is loaded in full, so a longer index costs nothing at runtime | `## Subdomains Covered` in every `SKILL.md`; the discipline is declared, not dispatched |
| Lazy loading **per subdomain** | **SUPPORTED** — references are read on demand, so a subdomain directory is loaded only when entered | `references/<subdomain>/<file>.md`; a flat file at the `references/` root fails the build |
| 90-day staleness rule | **NOT SUPPORTED** — the platform has no staleness mechanism and will happily load a stale skill | Enforced by `scripts/check_sources.py` (non-zero exit) and stated inline in every `SKILL.md` |
| Six-level precedence, no model-knowledge rank | **NOT SUPPORTED** — the platform does not merge skills or resolve conflicts | Declared per skill and centrally in `docs/skill-boundaries.md` §Precedence |

The two "NOT SUPPORTED" rows are the same finding as §0.1's multi-skill row: the platform activates
skills additively and resolves nothing. Both rules therefore live in content and tests, not in the
runtime. That is why they are enforced by scripts rather than trusted to the harness.

**Nothing in v2 changes the Section 0 verdict.** Native mode stands, the capability table stands, and
context limits remain UNKNOWN.
