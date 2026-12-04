# AI Engineering Super-Skills

A collection of comprehensive, discipline-specific **super-skills** for AI coding agents.

One skill = one complete professional domain.

| Instead of… | You get… |
|---|---|
| Rust async + Rust security + Rust testing + Rust errors + … | **Rust Engineering** |
| Android Compose + Android lifecycle + Android storage + … | **Android Engineering** |
| UI typography + UI color + UI layout + … | **UI Design** |

Activate one skill and the agent receives the entire knowledge package — no need to discover and
activate fifteen narrow skills, no context spent on dispatchers.

## The roles

| Role | Who | What they do |
|---|---|---|
| **Director** | You | Calls the shots; names which super-skills to activate |
| **Project Manager** | `procedure-engineering` | Plans, tracks, verifies, renders progress |
| **Art Director** | `branding` | Sets visual and voice rules per project |
| **Workers** | The 15 domain super-skills | Complete professional domains, ready to execute |

## Index vs. book

Each super-skill is deliberately split:

- **`SKILL.md` — the index.** ≤ 2,000 tokens. When to activate, what it owns, which subdomains it
  covers, how it behaves. Always the first thing loaded.
- **`references/<subdomain>/` — the book.** Deep material, loaded **only** when the task enters that
  subdomain. A Rust async database task loads `references/async/` and nothing else.

`references/index.md` maps subdomain → directory → files → token cost, so the agent knows what it is
buying before it buys it.

## Key mechanics

| Mechanic | Rule |
|---|---|
| **Explicit activation** | You name the skills; the agent loads only those. No guessing |
| **Strict boundaries** | Nine written seams decide where each discipline ends (`docs/skill-boundaries.md`) |
| **Precedence** | Six levels, highest first; model knowledge is not one of them |
| **90-day rule** | A skill more than 90 days past `last_verified` must be re-verified online before use |
| **Live dashboard** | Color-coded HTML checklist, updated at every status transition |
| **Brand per project** | `brand/tokens.json` is the only source of color, type, spacing, radius |

## Repository layout

```
skills-repo/
├── registry.yaml            # machine-readable index of every skill
├── AGENTS.md                # operating instructions for the agent using this repo
├── platform-adapter.md      # per-platform capability profiles
├── PROMPT.md                # the orchestrator spec this repo implements
├── docs/
│   ├── platform-findings.md # Section 0 gate: capability discovery + mode
│   ├── skill-boundaries.md  # nine seams, six-level precedence, worked examples
│   ├── usage-examples.md    # compositions, used as integration tests
│   └── execution/           # persisted checklist state + rendered dashboards
├── standards/               # cross-skill normative content, cited not copied
├── templates/               # canonical SKILL.md and CHECKLIST templates
├── skills/
│   ├── procedure-engineering/   # mandatory: workflow, approval gate, renderer
│   ├── branding/                # tokens, scaffolding, contrast, voice
│   ├── ui-design/ ux-design/ product-design/
│   ├── rust/ android/ web/ backend/ database/ devops/ ai-ml/ cybersecurity/
│   └── testing-qa/ code-review/ research-verification/ technical-documentation/
├── scripts/                 # repository-level tooling
└── tests/                   # system + content validation
```

Each skill:

```
skills/<name>/
├── SKILL.md              # the index, ≤ 2,000 tokens
├── references/
│   ├── index.md          # subdomain map with token estimates
│   └── <subdomain>/*.md  # the book
├── scripts/              # deterministic helpers (optional)
├── templates/            # blank schemas (optional)
├── tests/                # functional tests (optional)
├── metadata.yaml
└── CHANGELOG.md
```

## Activating

Name the skill. Composition is explicit and ordered — naming two skills does not merge them, it
applies them in precedence order:

> "Activate Procedure Engineering and Rust Engineering. Add a retrying webhook sender."

> "Activate UI Design and Branding. Build the settings page."

## Installing into a WorkBuddy environment

Skills are discovered from directories containing `SKILL.md`. The directory name must match the
frontmatter `name`; the test suite enforces this.

```bash
# user scope — available in every project
cp -r skills/* ~/.workbuddy-ai/skills/

# project scope — available only in this workspace
mkdir -p .workbuddy-ai/skills && cp -r skills/* .workbuddy-ai/skills/
```

On Windows, exclude build artifacts:

```bash
for d in skills/*/; do
  n=$(basename "$d")
  mkdir -p ~/.workbuddy-ai/skills/"$n"
  (cd "$d" && tar cf - --exclude=__pycache__ --exclude='*.pyc' .) \
    | (cd ~/.workbuddy-ai/skills/"$n" && tar xf -)
done
```

Discovery is live: a newly installed skill is invocable in the same session.

To remove: delete the 17 directories under `~/.workbuddy-ai/skills/`. Nothing else is modified.

## Validate

```bash
python tests/validate_system.py      # budget, sections, subdomains, links, duplication, registry
python tests/test_integration.py     # the documented compositions actually resolve
python tests/run_all.py              # everything: structure + skill tests + tooling smoke tests
python scripts/check_sources.py      # which skills are due under the 90-day rule
```

`validate_system.py` fails on: a `SKILL.md` over budget, a missing section, a flat reference file,
an unindexed reference, a broken path, registry drift, or a paragraph duplicated across two skills.

## Working principles

Correctness over speed · authoritative sources · no invented facts · no unnecessary complexity ·
modular and expandable · context-efficient · never silently discard requirements · never mark
unverified work complete · progress visible via color-coded HTML · brand consistency per project,
not global.

## Roadmap

The knowledge layer is complete; two workstreams are planned.

1. **Depth.** Every skill declares its subdomains in `## Subdomains Covered` but does not yet deliver
   a reference for each. Current state: 118 subdomains declared, 38 reference files. The target is
   7–8 reference units per engineering skill, with one file per unit.
2. **A consolidated CLI.** The ten scripts currently live inside individual skills, which makes them
   undiscoverable and unversioned. They will move behind one entry point — `aiskill` — with
   subcommands, stable `--json` output, and a `doctor` command, so the deterministic checks can run
   in CI or a terminal without an agent. The skills and the plugin remain the knowledge layer and
   the distribution layer; the CLI becomes the execution layer.

## License

MIT — see `LICENSE`.
