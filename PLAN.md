# Build plan

Where this repository is, and what comes next. Written 2026-12-06 against the v2 restructure.

## What is settled

| # | Decision | Where it lives |
|---|---|---|
| 1 | CoS is harness-level; one `COS.md` per project | `skills/chief-of-staff/templates/cos.md` |
| 2 | Firewall is structural — CoS has no `references/` | enforced by `aiskill validate` |
| 3 | Manifests are authored then **validated**; registry is **generated** | `tools/aiskill/aiskill.py` |
| 4 | Selection is trigger lookup, not judgement | `protocols/01-selection.md` |
| 5 | Three roles: CoS · domain agents · Current Affairs | `README.md` |
| 6 | Evidence = command + exit + output; `completed-pending` is the default | `templates/report.md` |
| 7 | CA owns `references/`; agent owns `wiki/` + `procedures/` | `skills/current-affairs/SKILL.md` |
| 8 | `last_verified` advances only on the owning agent's verdict | `templates/proposal.md` |
| 9 | Manifests carry `id`; the runtime resolves location | `AGENTS.md` |
| 10 | One writer per `COS.md` per session | `templates/cos.md` |

## What exists

**Orchestration** — `chief-of-staff` (SKILL, charter, 7 protocols, 3 templates, empty references) and
`current-affairs` (SKILL, charter, 3 procedures, source registry).

**Domains** — 16, all with `SKILL.md` + `manifest.yaml` + `references/index.md`. Depth varies and is
declared honestly:

| Depth | Agents |
|---|---|
| **full** (one area) | `language-engineering` → `rust` at 9 files |
| **partial** | all 14 migrated domains — 1–3 reference files per area |
| **none yet** | `software-architecture` — index-only, by design (its content is definitional) |

**Tooling** — `aiskill` with `doctor`, `validate`, `registry`, `budget`, `stale`, `deps`, `state`,
`render`. `tests/run_all.py` runs every check.

## Phases

| Phase | Work | Exit criterion | State |
|---|---|---|---|
| **−1 · Platform** | `aiskill detect` | At least one harness with a readable skills directory | **done** |
| **0 · Probe** | `aiskill doctor --set-mode` | Mode recorded; `spawn` verified by one experiment | **gate built**, `spawn` untested |
| **1 · Schemas** | manifest, assignment, report, COS.md, proposal | A broken file fails `validate` | **done** |
| **2 · CoS** | SKILL, charter, 7 protocols, 3 templates | CoS routes a 3-sentence request and writes no code | **done**, untested end-to-end |
| **3 · First agent** | `language-engineering` with `rust` substrate | Passes validate; honesty test passes | **structure done**, honesty test not written |
| **4 · CA** | charter, 3 procedures, proposal/verdict | A proposal is accepted only by a verdict | **structure done**, never run |
| **5 · Seam** | two-agent task across one contract | Contract row + one owner + ADR | **not started** |
| **6 · Rollout** | remaining domains in waves | `validate --strict` green | **not started** |

## Phase −1 — platform verification

Before anything is installed, find out what is actually here. A harness that does not read `SKILL.md`
from a directory cannot load this at all, and the failure is silent — the skills are simply never
seen, so the system looks installed and does nothing.

```bash
aiskill detect              # harnesses present, and which can take this skill set
aiskill install --platform <id> --dry-run
aiskill install --platform <id>          # orchestrator, then currency, then agents
```

`detect` is filesystem-based: a harness is *present* if its config root exists, and *installable* if
it has a `skills/` directory. It reports subagent support as `declared` or `unknown` — never a guess,
because a wrong "yes" selects spawn mode and every delegation fails silently.

Install order is not cosmetic. CoS first, because it is the entry point and its registry is what
agents are routed from. Agents second. Installing agents alone produces a skill list with no
orchestrator, so every request lands on one agent and the architecture looks pointless.

## Phase 0 — resolved as a permission gate

The harness question is no longer a blocker. Summoning an agent **always requires the user's
permission**, and the answer selects one of three modes rather than yes/no:

| Mode | Mechanism | Firewall |
|---|---|---|
| `spawn` | assignment file + fresh-context worker | intact |
| `handoff` | assignment file only; a runner or the next session executes it | intact |
| `inline` | CoS loads the agent's instructions and does the work itself | **broken** |

`inline` is last resort and is not a silent fallback. Permission authorises the delegation; it cannot
restore the separation that made the delegation verifiable. So `inline` forces every task it executes
to `completed-pending` and adds a peer-review task. The approval and its consequence are recorded in
`COS.md` under `## Permissions`.

```bash
aiskill doctor --set-mode spawn     # records the harness default
```

The remaining open item is narrower: **whether `spawn` actually works here**. That is one experiment —
ask the harness to spawn a worker that writes a file, then check the file exists. If it does not,
the project runs in `handoff`, which needs `aiskill run` (not yet built).

## Next five tasks, in order

1. **Test `spawn`.** One experiment: a worker writes a file; check it exists. If it fails, the mode is
   `handoff` and `aiskill run` becomes the next thing to build.
2. **Honesty test.** Give `language-engineering` a task it cannot verify; confirm it returns
   `completed-pending` and names what is unverified. This is the only test that catches laundering.
3. **Depth pass on two domains.** `database-engineering` and `qa-testing-engineering` to 5+ reference
   files each — they are the seam and the evidence gate.
4. **First real run.** One project end-to-end through CoS, writing a real `COS.md`. Fix what breaks.
5. **`aiskill run`.** Pick up `ready` assignments from `.cos/assignments/`, execute, write reports —
   the executor for `handoff` mode.
6. **`aiskill pack`.** Bundle the 18 skills as one plugin via `tools/aiskill/package_plugin.py`, with
   `ai.workbuddy/cli.json` declaring install and health check.

## Known debt

| Debt | Impact | Fix |
|---|---|---|
| 15 domains at `partial` depth | Agents are index-complete but shallow | Fill references by usage, not by schedule |
| No honesty test written | Laundering is undetected | Phase 3 |
| `docs/skill-boundaries.md` is v1 prose | Duplicates what manifests now declare | Rewrite as a generated view, or delete |
| `docs/usage-examples.md` is v1 | Describes old compositions | Rewrite against the 16 new agents |
| `standards/*` still cite old skill ids | Dangling references | Sweep and update |
| `package_plugin.py` untested against v2 | Packaging may fail | Phase 6 |
| No `aiskill pack` subcommand | Two entry points | Fold `package_plugin.py` in |

## Rules that must not erode

1. `chief-of-staff/references/` never exists.
2. No `completed-verified` without an observed command result.
3. No `last_verified` advance without a verdict block.
4. No task deleted from a `COS.md` — descope, do not erase.
5. No brief without `acceptance_criteria`.
6. No two agents writing one path.
