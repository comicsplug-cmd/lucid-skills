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
| **0 · Probe** | `aiskill doctor` | The subagent question answered | **open** — see below |
| **1 · Schemas** | manifest, assignment, report, COS.md, proposal | A broken file fails `validate` | **done** |
| **2 · CoS** | SKILL, charter, 7 protocols, 3 templates | CoS routes a 3-sentence request and writes no code | **done**, untested end-to-end |
| **3 · First agent** | `language-engineering` with `rust` substrate | Passes validate; honesty test passes | **structure done**, honesty test not written |
| **4 · CA** | charter, 3 procedures, proposal/verdict | A proposal is accepted only by a verdict | **structure done**, never run |
| **5 · Seam** | two-agent task across one contract | Contract row + one owner + ADR | **not started** |
| **6 · Rollout** | remaining domains in waves | `validate --strict` green | **not started** |

## The open question that blocks Phase 0

> **Can this harness spawn a fresh-context worker and receive a result back?**

- **Yes** → live orchestration. Assignments are files; spawn prompts point at them; reports return
  in-band.
- **No** → file handoff. Assignments land in `.cos/assignments/`, a runner executes them
  sequentially, reports land in `.cos/reports/`.

These produce **different file layouts**. Building the wrong one costs a rewrite of every protocol.
`aiskill doctor` reports it as `UNKNOWN` because no script can answer it — it has to be observed.

## Next five tasks, in order

1. **Answer Phase 0.** One experiment: ask the harness to spawn a worker that writes a file, then
   check the file exists.
2. **Honesty test.** Give `language-engineering` a task it cannot verify; confirm it returns
   `completed-pending` and names what is unverified. This is the only test that catches laundering.
3. **Depth pass on two domains.** `database-engineering` and `qa-testing-engineering` to 5+ reference
   files each — they are the seam and the evidence gate.
4. **First real run.** One project end-to-end through CoS, writing a real `COS.md`. Fix what breaks.
5. **`aiskill pack`.** Bundle the 18 skills as one plugin via `tools/aiskill/package_plugin.py`, with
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
