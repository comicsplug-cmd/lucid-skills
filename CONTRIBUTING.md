# Contributing

## Before adding or changing a skill

1. Read `docs/platform-findings.md` — it constrains what is possible here.
2. Read `docs/skill-boundaries.md` — the seam rules decide whether your content belongs in this
   skill, in another skill, or in `standards/`.
3. Check `registry.yaml` — one skill per discipline. A new skill needs a discipline it alone owns.

## Rules

### Budget

`SKILL.md` must stay **≤ 2000 tokens**, and the number is **measured**, not estimated. `aiskill
budget` counts with `cl100k_base` when `tiktoken` is installed; the largest current file is 1862,
so the budget holds with ~7% headroom.

When no tokenizer is available the tool falls back to `chars/4.3` and labels the output
`estimated`, and an over-budget result is a **warning, not an error** — a hard gate on an
unmeasured number is a claim nobody checked. This is not pedantry: v1 counted *words* and called
them tokens, then v2 counted `chars/4` and believed it. Measured, `chars/4` over-counts by
5.8–16.7% on every file, which is what made five files look over budget when none were.

One number, one place: `TOKEN_BUDGET` in `tools/aiskill/aiskill.py`. If content does not fit, it
belongs in `references/`; do not tune the estimator to pass.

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

Citations in backticks fall into two classes and resolve against **two different bases**. Mixing
them up is the single most expensive bug this repo has had — v1 shipped 61 citations that
resolved to nothing.

| Class | Example | Resolves from |
|---|---|---|
| Intra-skill | `` `../templates/cos.md` ``, `` `references/index.md` `` | the citing file's own directory |
| Bundle-level | `` `standards/testing.md` ``, `` `docs/skill-boundaries.md` `` | the bundle root |

Bundle-level resources are shared by design — one writer, many readers — so the citation is a
**stable identifier**, always written the same way regardless of how deeply the citing file is
nested. Do not "fix" one to `../../standards/x.md`: that is correct at exactly one nesting depth
and silently wrong one level deeper. `aiskill validate` enforces both classes.

`aiskill install` copies `standards/` next to the installed skills dir so these identifiers still
resolve after installation. `aiskill doctor` reports it as a blocking failure if it is missing.

## Changing a standard

Edit the file in `standards/`, then update `CHANGELOG.md` at the repository root and note the
change in each affected skill's `CHANGELOG.md`. A standard change that silently alters a skill's
behavior is a defect.

## Before opening a change

```bash
./bin/aiskill validate     # structure, budget, citations, boundaries
./bin/aiskill deps         # boundary map — cycles here are mutual seams, not bugs
./bin/aiskill registry     # regenerate the CoS index
python3 tests/run_all.py   # all of the above plus detection and render smoke test
```

`tests/run_all.py` is the gate. Report what you verified, not what you believe.

## Regenerating metadata

`skills/chief-of-staff/registry/domains.yaml` is generated — never hand-edit it. It is built from
every skill's `manifest.yaml` plus what is actually on disk, so a manifest that claims something
the filesystem contradicts is an error, not a formatting issue:

```bash
./bin/aiskill registry              # regenerate
./bin/aiskill validate              # fails if the registry is stale or a manifest lies
./bin/aiskill budget                # SKILL.md token budget, chars/4
./bin/aiskill stale                 # references past their 90-day review window
```

`depth:` in a manifest is recomputed from the number of files on disk. Declare an area
`unbuilt` when it is planned but empty; declaring it anything else fails validation.

