# Lucid Skills

A coordinated set of specialist agents for software and marketing work, an orchestrator that decides who
does what, and a maintenance agent that keeps the facts true.

Three roles, and they do not overlap:

| Role | Owns | Never does |
|---|---|---|
| **Chief of Staff** | Scope, selection, delegation, coordination, reporting | Specialist work of any kind |
| **Domain agents** | Execution and judgement inside one discipline | Redefine project scope |
| **Current Affairs** | Currency of external facts | Change behaviour, or grade its own work |

Twenty-eight domain agents: sixteen for software and design, twelve for marketing, growth, and
advertising.

## Why this shape

A single agent asked to do everything gets shallower as the project gets bigger. Splitting into agents
fixes that and creates two new problems: who decides, and who remembers. So:

- **The orchestrator has no domain knowledge.** `chief-of-staff` has no `references/` directory —
  structurally, not by instruction. It cannot substitute for a specialist because it has nothing to
  load. `aiskill validate` fails the build if that directory appears.
- **Knowledge is paged, not accumulated.** Each agent's `SKILL.md` is an index under a 2,000-token
  budget. Depth lives in `references/<area>/` and loads only when the task enters that area.
- **Facts and method are separate files.** `references/` is external truth, maintained by
  `current-affairs` via proposals. `procedures/` is chosen method, owned by the agent. `wiki/` is
  earned knowledge, owned by the agent. Nothing writes across that line.
- **Nothing is verified by the party that produced it.** A subagent's claim enters as
  `completed-pending`. Only an observed command result promotes it. `current-affairs` cannot accept
  its own proposal.

## The marketing family

Twelve agents, added as a family rather than twelve unrelated skills, because the seams between them are
where most marketing work actually fails.

| Agent | Answers | Hands off to |
|---|---|---|
| `marketing-strategy` | Where we spend attention, and what we expect back | media buying, content, creative |
| `market-research` | What is true about the market, competitors, and buyers | strategy, brand, copy |
| `brand-strategy` | What the brand stands for, and how it sounds | copy, design, motion, video |
| `seo-engineering` | Which queries we can win, and what blocks them | content, web engineering |
| `content-marketing` | What is worth publishing, and how it gets seen | social, creative |
| `paid-advertising` | How campaigns are structured, paced, and tested | creative, analytics |
| `advertising-copywriting` | The words that make someone act | design, motion, video |
| `advertising-graphic-design` | Static creative that reads at real size | paid, social |
| `motion-graphics` | Animated sequences that carry the message | paid, social |
| `video-advertising` | Filmed work: concept, shoot, edit | paid, social |
| `social-media-marketing` | Presence, cadence, and community | content, paid |
| `marketing-analytics` | What the numbers can and cannot support | strategy, paid |

Every one of them is bound by `standards/claims-and-disclosure.md`: substantiation before assertion, no
fabricated proof, disclosure of material connection, and refusal as a legitimate deliverable. That file
is the reason a marketing agent can be trusted with a budget and a publish button.

**Not built, and not improvised:** local SEO, app store optimisation, affiliate marketing, influencer
contracting, marketing automation engineering, sales enablement, reputation management, PR and crisis
communications. They are named in the catalogue and absent here; the agents that touch their edges say
so and escalate.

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
├── <engineering|design|quality>/  ×16
│                            SKILL.md · manifest.yaml · references/ · wiki/
└── <marketing>/             ×12, same anatomy
                             SKILL.md · manifest.yaml · references/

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

One line, from any machine with `python3` and `git`:

```bash
curl -fsSL https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.sh | bash
```

It fetches a checkout, finds every harness on the machine, installs `chief-of-staff` first, then
`current-affairs`, then the agents, and prints the one thing it cannot do for you — recording how the
harness may summon an agent. No sudo, nothing written outside `$HOME`, safe to re-run.

```bash
./install.sh --platform workbuddy      # one harness
./install.sh --dir /tmp/test --dry-run # verify without touching a harness
./install.sh --force                   # overwrite existing skills
```

### As a plugin

For harnesses with a plugin market, the repo also builds a plugin tree:

```bash
python3 tools/aiskill/package_plugin.py --target ~/.workbuddy/plugins/marketplaces/workbuddy-plugins-local/lucid-skills
```

One rule governs that package, and breaking it fails silently: **the manifest may not declare
`skills` or `category`.** The client's validator allows only `$schema`, `name`, `version`,
`description`, `author`, `homepage`, `repository`, `license`, `keywords`, `extensions`; skills are
found by walking `skills/`. A package that declares them is rejected, cannot be installed, and the
harness quietly keeps serving whatever it already had — so the update looks like it did nothing.

The build also emits `ai.workbuddy/assets/icon.svg`, and takes `name` from the target directory
because the client requires the two to match. Validate before registering:

```bash
python3 <plugin-creator>/scripts/validate_plugin.py <plugin-dir>
python3 <plugin-creator>/scripts/register_plugin.py <plugin-dir>
```

**Two channels reach a harness, and they must move together.** A harness reads the plain skills
directory (`~/.workbuddy/skills/` for workbuddy) *and* every enabled plugin's `skills/` tree. Update
only one and they silently diverge — the exact failure 1.2.0 produced. Either update both:

```bash
python3 tools/aiskill/aiskill.py install --platform workbuddy --force
python3 tools/aiskill/package_plugin.py --target <marketplace>/lucid-skills
```

or pick one and disable the other, so there is nothing to keep in step. To check they agree:

```bash
diff -rq <plugin>/skills ~/.workbuddy/skills   # only unrelated skills should appear
```

### The manual path

Four steps, in this order. Each one gates the next — installing into a harness that cannot read
`SKILL.md` directories is wasted work, and installing agents before the orchestrator leaves the
registry pointing at nothing.

```bash
# 1. what harnesses exist here, and can they run this?
python3 tools/aiskill/aiskill.py detect

# 2. check the repo itself is sound
python3 tools/aiskill/aiskill.py doctor

# 3. install — orchestrator first, then the agents
python3 tools/aiskill/aiskill.py install --platform workbuddy --dry-run
python3 tools/aiskill/aiskill.py install --platform workbuddy

# 4. work
#    "Plan this: <objective>. Then delegate it."
```

**Step 1 — `detect`** scans for known harnesses (`workbuddy`, `codebuddy`, `codex`, `claude`,
`copilot`, `gemini`, `opencode`, `agents`, `hermes`) and reports which have a skills directory this
set can be installed into. It cannot detect subagent support from disk — that is `declared` or
`unknown`, never a guess, because a wrong "yes" silently selects spawn mode and every delegation
fails.

**Step 3 — `install`** copies `chief-of-staff` first, then `current-affairs`, then the agents. Order
is deliberate: CoS is the entry point and its registry is what the agents are routed from. Nothing is
overwritten without `--force`.

**Step 2 — `doctor`** then records how this harness may summon an agent (`--set-mode`), which is the
one thing no script can determine.

## The order, and why

```
detect → doctor → install CoS → install agents → work
```

Skipping `detect` is the expensive mistake: a harness without a readable skills directory cannot load
any of this, and the failure is silent — the skills are simply never seen. Skipping the CoS-first
ordering is the confusing one: agents appear in the skill list with no orchestrator to route them, so
every request goes to a single agent and the architecture looks pointless.

## Maintaining it

```bash
python3 tools/aiskill/aiskill.py detect       # harnesses present, and compatibility
python3 tools/aiskill/aiskill.py install --platform <id> [--dry-run] [--force]
python3 tools/aiskill/aiskill.py validate     # structure, budget, depth, registry
python3 tools/aiskill/aiskill.py budget       # token cost per skill
python3 tools/aiskill/aiskill.py deps         # boundary map, mutual seams
python3 tools/aiskill/aiskill.py stale --due  # skills past their re-verification window
python3 tools/aiskill/aiskill.py registry     # regenerate the router table
python3 tests/run_all.py                      # all of the above
```

Adding an agent is a directory, not a plugin:

```bash
mkdir -p skills/<new-agent>/references/<area>
# SKILL.md (index, ≤2000 tokens), manifest.yaml (triggers, refuses, depth),
# references/index.md, references/<area>/*.md, CHANGELOG.md
aiskill registry && aiskill validate
```

Adding a language to `language-engineering` is a subdirectory, not an agent:

```bash
mkdir -p skills/language-engineering/references/languages/go
# write README.md and index.md, add to substrates: and depth: in manifest.yaml
aiskill validate
```

## Status

28 domain agents, 2 orchestration roles. Depth is uneven and declared:

| Group | Reference files | Approx. words |
|---|---|---|
| Marketing family (12) | 5–6 each | 2,900–3,900 |
| `software-architecture` | 6 | 3,900 |
| `language-engineering` | 10 (rust only) | 6,100 |
| `ui-design` | 6 | 4,200 |
| Remaining engineering and design agents (11) | 2 each | 1,100–1,500 |

`manifest.yaml` declares `depth:` honestly per area, and CoS routes on it — a thin agent is routed as
thin, not hidden. The eleven agents still at one file per area are the next pass; `current-affairs` is
deliberately thin because its procedures, not its references, carry the method.

`docs/skill-boundaries.md` records the seams. The manifests are authoritative; that file is the
human-readable view.

## License

MIT — see `LICENSE`.
