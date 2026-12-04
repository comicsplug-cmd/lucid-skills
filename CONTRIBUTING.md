# Contributing

## Before adding or changing a skill

1. Read `docs/platform-findings.md` — it constrains what is possible here.
2. Read `docs/skill-boundaries.md` — the seam rules decide whether your content belongs in this
   skill, in another skill, or in `standards/`.
3. Check `registry.yaml` — one skill per discipline. A new skill needs a discipline it alone owns.

## Rules

### Budget

`SKILL.md` must stay **≤ 2,000 tokens**. If it does not fit, the content belongs in `references/`.
The test computes an estimate and fails the build above budget; do not tune the estimator to pass.

### No duplication

Normative text lives in `standards/` or in the owning skill. Other skills cite it. The validator
flags verbatim paragraph reuse across `SKILL.md` files.

### Required sections

Every `SKILL.md` contains, in order: Purpose, When to activate, When NOT to activate, Scope,
Expertise, Workflows, Standards, Limitations, Reference index, Verification, Interactions,
Precedence.

### Required files

```
skill/
├── SKILL.md
├── references/
│   ├── index.md              # subdomain map + token estimate per file
│   └── <subdomain>/*.md      # the book; never a flat file at references/ root
├── metadata.yaml             # name, version, family, sources, requires, defers_to, last_verified
└── CHANGELOG.md
```

Optional: `scripts/`, `templates/`, `examples/`, `tests/`.

### Frontmatter

```yaml
---
name: skill-name            # must equal the directory name
description: "Third person. What it does AND when to use it. This is the only text always resident."
agent_created: true
---
```

The `description` is the entire discovery surface. Write it for the moment the skill should fire,
and include the words a user would actually say.

### References

- Every file lives at `references/<subdomain>/<file>.md`. A file directly under `references/` fails
  the build: the subdomain directory is what makes lazy loading selective.
- Every file must be listed in `references/index.md` with a token estimate.
- Every reference file opens with `source`, `url`, `license`, `last-checked`, `applies-to`.
- Do not add a reference file the index does not mention — it will never be loaded.

### Subdomains

`SKILL.md` must declare the discipline in `## Subdomains Covered`, at least three entries. This is
what makes a super-skill a super-skill rather than a narrow skill with a broad name.

### Scripts

- Python 3.11+, standard library only unless a dependency is justified in `metadata.yaml`.
- Non-zero exit on failure; no interactive prompts; `--help` works.
- A script referenced by a `SKILL.md` must have a test in the owning skill's `tests/`.

### Links

Relative links must resolve. Absolute `http(s)` links are allowed only in `references/` and
`docs/`, where they carry an access date.

## Changing a standard

Edit the file in `standards/`, then update `CHANGELOG.md` at the repository root and note the
change in each affected skill's `CHANGELOG.md`. A standard change that silently alters a skill's
behavior is a defect.

## Before opening a change

```bash
python tests/validate_system.py
python tests/test_integration.py
python tests/run_all.py
```

All three must pass. Report what you verified, not what you believe.

## Regenerating metadata

`metadata.yaml` and `CHANGELOG.md` for most skills are generated from `registry.yaml`, the
`SKILL.md` frontmatter, and the filesystem:

```bash
python scripts/gen_metadata.py --dry-run   # see what would change
python scripts/gen_metadata.py             # fill in what is missing
```

Files marked `generated: true` are overwritten; hand-written metadata (with real `sources`
entries) is left alone. Do not hand-edit a generated file — change the source and regenerate.
