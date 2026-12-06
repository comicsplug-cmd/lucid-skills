# Platform Adapter

Select the platform and apply the corresponding profile. A profile is only usable once its rows
say **VERIFIED**. Anything marked VERIFY is unknown and must be treated as unsupported.

Profiles are filled by running Section 0 discovery on the target platform. Do not copy a profile
from another platform.

## Workbuddy

**Status: VERIFIED 2026-12-03.** Evidence: `docs/platform-findings.md`.

- **Skill mechanism:** VERIFIED. Directory-based discovery. A folder containing `SKILL.md` is a
  skill. User scope `~/.workbuddy-ai/skills/<name>/`; project scope
  `.workbuddy-ai/skills/<name>/`; plugin scopes under `~/.workbuddy-ai/plugins/cache/*`.
  Frontmatter requires `name` and `description`; `agent_created: true` marks agent-authored skills.
- **Multi-skill:** VERIFIED. Activation is additive, one skill per invocation, no platform-level
  merge or conflict resolution. Precedence must be declared inside the skills.
- **Rendering:** VERIFIED. Inline HTML/SVG widget surface plus a file preview panel for local
  `.html`. No local-file fallback needed, though the renderer still writes a real file so state
  survives the session.
- **Reference loading:** VERIFIED lazy. Only `name` + `description` stay resident; `SKILL.md` loads
  on activation; `references/` load only when read.
- **Script execution:** VERIFIED. Sandboxed by default; escalation requires explicit approval.
  Python 3.13.14 and PyYAML 6.0.3 confirmed present.
- **Context limits:** UNKNOWN. No published per-skill ceiling. Self-imposed 2000-token budget,
  measured with `cl100k_base` (chars/4.3 fallback, labelled as such),
  enforced by `tests/run_all.py`.
- **Fallback:** none required (Native mode).

## Codex (OpenAI)

**Status: UNVERIFIED.** No discovery run performed in this build. Treat as unsupported.

- Skill mechanism: VERIFY — check for skills directory support
- Multi-skill: VERIFY
- Rendering: VERIFY
- Fallback: `AGENTS.md` with section headers

## OpenCode

**Status: UNVERIFIED.** No discovery run performed in this build. Treat as unsupported.

- Skill mechanism: VERIFY
- Multi-skill: VERIFY
- Rendering: VERIFY
- Fallback: `.opencode/rules/` with clear boundaries

## Z AI

**Status: UNVERIFIED.** No discovery run performed in this build. Treat as unsupported.

- Skill mechanism: VERIFY
- Multi-skill: VERIFY
- Rendering: VERIFY
- Fallback: system prompt with inline structure

## Unknown Platform

- Mode: **Prompt**
- Architecture: single compressed prompt with clear section separators
- Rendering: local HTML file generation only
- Consequence: `SKILL.md` bodies are concatenated, so the 2000-token budget applies to the whole
  bundle. Load at most three skills at once in this mode.

## Adaptation notes for this repository

Two deviations from `templates/SKILL.template.md` are required by the Workbuddy runtime. Both are
additive — no template field is removed.

| Template field | This repository | Why |
|---|---|---|
| `name: [Skill Name]` | `name` = kebab-case skill id, plus `display_name` for the human title | Discovery is directory-based and the frontmatter `name` must match the directory. A display-style `name` ("Procedure Engineering") would not resolve to `skills/procedure-engineering/`. |
| `description` (absent) | `description` added, third person | The description is the entire discovery surface on this platform: it is the only text always resident, and it decides whether the skill fires. |

`id` remains the canonical identifier and equals the directory name. `family` is restricted to
`engineering | design | quality` as the template specifies.
