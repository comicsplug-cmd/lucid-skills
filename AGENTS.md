# AGENTS.md

Operating instructions for an agent working **in this repository**. For an agent *using* the
skills, the entry point is `README.md` and `registry.yaml`.

## You are in a skills repository

The artifacts are instructions, not an application. There is no server to run. Correctness means:
budget respected, links resolve, boundaries honored, no duplicated normative text.

## Activation model

- Activation is **explicit**. A skill loads when the user names it or when its `description`
  clearly matches the request. Never preload skills "in case they are useful."
- Load `SKILL.md` first. Load a `references/` file only when the task needs it, using
  `references/index.md` to choose.
- Multiple active skills are **additive**, not merged. Resolve conflicts by the precedence order
  below, never by whichever text appeared last.

## Precedence (highest first)

1. User instructions
2. `procedure-engineering`
3. Active domain engineering super-skill
4. Active design / quality super-skill
5. Project `brand/` assets
6. `standards/`

Generic model knowledge is **not a level**. It is the default when nothing above applies, which is
why a recalled API signature loses to any written source (`standards/research.md` §5).

## Hard rules

1. `procedure-engineering` governs *how* work proceeds in every non-trivial task. It does not
   govern *what* the domain answer is.
2. Never state that code compiles, passes, or works without a command result in the current
   session.
3. Never mark a checklist item `completed-verified` without evidence.
4. `brand/tokens.json` is the only source of color, type, spacing, and radius in UI output.
   Hardcoded hex in a component is a defect.
5. Security requirements come from `standards/security-baseline.md` and `cybersecurity`.
   Application of them is the engineering skill's job.
6. Never edit a `SKILL.md` to make a test pass. Fix the skill or fix the test's premise, and say
   which you did.
7. Reference files are lazy **and per-subdomain**. A file must live at
   `references/<subdomain>/<file>.md` and be listed in `references/index.md`; an unindexed or
   top-level file is content nobody loads.
8. A skill more than **90 days** past `last_verified` must be re-verified online before use. Run
   `python scripts/check_sources.py` to see which are due.

## Editing conventions

- Keep `SKILL.md` ≤ 2,000 tokens. Move detail to `references/<subdomain>/`.
- Declare the discipline in `## Subdomains Covered`; the validator requires at least three.
- Add a `CHANGELOG.md` entry in the skill and at the repository root for any behavior change.
- Update `registry.yaml` in the same change that adds, renames, or removes a skill.
- When you change a standard, check every skill that cites it.

## Verify before claiming

```bash
python tests/validate_system.py
python tests/run_all.py
```

Report the actual output. If a check is skipped, say it was skipped and why.

## Progress rendering

Long tasks render a color-coded checklist via
`skills/procedure-engineering/scripts/render_checklist.py`, with state persisted at
`docs/execution/<task-id>.json`. Statuses and their colors are fixed:
`completed-verified` `#22c55e`, `completed-pending` `#3b82f6`, `blocked` `#ef4444`,
`in-progress` `#eab308`, `needs-input` `#a855f7`, `not-started` `#6b7280`.
