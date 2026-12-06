# AI Engineering Skills

A coordinated set of specialist agents for software work, plus an orchestrator that decides who does
what, and a maintenance agent that keeps the facts true.

Three roles, and they do not overlap:

| Role | Owns | Never does |
|---|---|---|
| **Chief of Staff** | Scope, selection, delegation, coordination, reporting | Specialist work of any kind |
| **Domain agents** | Execution and judgement inside one discipline | Redefine project scope |
| **Current Affairs** | Currency of external facts | Change behaviour, or grade its own work |

## Why this shape

A single agent asked to do everything gets shallower as the project gets bigger. Splitting into agents
fixes that and creates two new problems: who decides, and who remembers. So:

- **The orchestrator has no domain knowledge.** `chief-of-staff` has no `references/` directory —
  structurally, not by instruction. It cannot substitute for a specialist because it has nothing to
  load. `aiskill validate` fails the build if that directory appears.
- **Knowledge is paged, not accumulated.** Each agent's `SKILL.md` is an index under a token budget.
  Depth lives in `references/<area>/` and loads only when the task enters that area.
- **Facts and method are separate files.** `references/` is external truth, maintained by
  `current-affairs` via proposals. `procedures/` is chosen method, owned by the agent. `wiki/` is
  earned knowledge, owned by the agent. Nothing writes across that line.
- **Nothing is verified by the party that produced it.** A subagent's claim enters as
  `completed-pending`. Only an observed command result promotes it. `current-affairs` cannot accept
  its own proposal.

## Layout

```
skills/
├── chief-of-staff/          orchestrator — no references/, by design
│   ├── SKILL.md             role, firewall, load discipline
│   ├── AGENTS.md            charter, gates, failure semantics, degraded mode
│   ├── registry/            domains.yaml — generated router table
│   ├── protocols/           intake · selection · delegation · coordination
│   │                        failure · integration · completion
│   └── templates/           cos.md · assignment.md · report.md
├── current-affairs/         knowledge currency
│   ├── procedures/          sweep · propose · escalate
│   └── references/sources/  which authority is authoritative for which area
└── <domain>/  ×16           SKILL.md · manifest.yaml · references/ · procedures/ · wiki/
                             (+ pending/ for CA proposals)

tools/aiskill/               the execution layer
tests/run_all.py             every check, one command
docs/                        boundaries, platform notes, examples
standards/                   cross-skill normative content, cited not copied
```

## The per-project file

The only artifact CoS creates inside a project is `COS.md`, at the project root. It is the brief, the
checklist, the contract table, the decision log, and the resume point — one file.

```bash
aiskill render --cos COS.md          # HTML checklist dashboard
aiskill state show --cos COS.md      # plain table
aiskill state set --cos COS.md --task P2.1 --status completed-verified
```

See `docs/examples/COS.example.md` for a filled-in one and `skills/chief-of-staff/templates/cos.md`
for the rules.

## Using it

```bash
# 1. probe the environment — this answer selects the concurrency model
python3 tools/aiskill/aiskill.py doctor

# 2. install (harness-level, not per project)
cp -r skills/* ~/.workbuddy/skills/

# 3. work
#    "Plan this: <objective>. Then delegate it."
```

`doctor` asks the one question no script can answer: *can this harness spawn a fresh-context worker?*
Yes means live orchestration. No means sequential file handoff, which is slower but resumable.

## Maintaining it

```bash
python3 tools/aiskill/aiskill.py validate     # structure, budget, depth, registry
python3 tools/aiskill/aiskill.py budget       # token cost per skill
python3 tools/aiskill/aiskill.py deps         # boundary map, mutual seams
python3 tools/aiskill/aiskill.py stale --due  # skills past their re-verification window
python3 tools/aiskill/aiskill.py registry     # regenerate the router table
python3 tests/run_all.py                      # all of the above
```

Adding a language is a directory, not an agent:

```bash
mkdir -p skills/language-engineering/references/languages/go
# write README.md and index.md, add to substrates: and depth: in manifest.yaml
aiskill validate
```

## Status

16 domain agents, 2 orchestration roles. Only `language-engineering` has full reference depth
(`rust` at 9 files); most others are index-complete with partial references. `manifest.yaml` declares
`depth:` honestly per area, and CoS routes on it — a thin agent is routed as thin, not hidden.

`docs/skill-boundaries.md` records the seams. The manifests are authoritative; that file is the
human-readable view.

## License

MIT — see `LICENSE`.
