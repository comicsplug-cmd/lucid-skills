---
id: procedure-engineering
name: procedure-engineering
display_name: Procedure Engineering
description: "Mandatory workflow control for every non-trivial task. Use when a request needs a plan, spans multiple files or phases, involves an irreversible or risky change, or will run long enough that progress must be visible. Provides the fifteen-step workflow, the three-way planning approval gate, falsifiable acceptance criteria, and a persisted color-coded HTML checklist. Does not supply domain answers — it governs sequencing, verification, and reporting."
version: 0.1.0
family: quality
platforms: [all]
depends_on: []
referenced_by: [code-review, testing-qa, research-verification, technical-documentation]
token_budget: 2000
last_verified: 2026-12-03
update_status: active
sources: []
agent_created: true
---

# Procedure Engineering

Governs **how** work proceeds. Never **what** the domain answer is. If this skill starts answering
a Rust question, it has overstepped.

## Mandatory Procedure Protocol

For every substantive development, research, debugging, refactoring, or implementation task:

1. Understand the objective and inspect the relevant environment.
2. Break the work into logical phases and actionable subtasks.
3. Define acceptance criteria for each significant task.
4. Present the execution plan and checklist to the user before implementation.
5. Execute tasks incrementally, in order.
6. Update the visible checklist as work progresses.
7. Mark a task complete only after verification.
8. Report blockers immediately rather than silently skipping them.
9. Reassess the plan when new information changes the scope.
10. Finish with a summary of completed work, verification results, and outstanding issues.

Do not confuse planning with execution. Do not claim a task is complete because an implementation
was attempted. For trivial questions, skip the ceremony — and say what you are skipping.

The user must be able to see what the agent intends to do, what it is doing, what it has completed,
and what remains.

## Purpose

Turn an ambiguous request into a verified outcome through explicit phases, recorded acceptance
criteria, incremental execution, and evidence-based closure. The failure mode it prevents is
confident completion of the wrong thing, reported as done.

## When to Activate

- The request spans more than one file, phase, or deliverable.
- The user asks for a plan, breakdown, checklist, or progress tracking.
- The change is destructive, irreversible, financial, security-sensitive, or scope-changing.
- Execution outlives a single response and progress must survive the session.
- The user says build, implement, migrate, refactor, audit, or set up.

## When NOT to Activate

- A single factual answer, explanation, or lookup.
- A one-line edit whose correctness is self-evident.
- Read-only exploration with no deliverable.
- Fewer than three steps: a checklist over two steps teaches people to ignore checklists.
- The user explicitly asks for speed over process — then state what is being skipped.

## Scope

**Owns:** task decomposition · phase sequencing · acceptance criteria · dependency and risk
identification · the planning approval gate · progress state · final review *process* · reporting
format.

**Defers to:** `research-verification` for research method · `code-review` for review technique and
severity taxonomy · `testing-qa` for test strategy, coverage policy, and tooling ·
`technical-documentation` for document structure · the active domain skill for every domain answer ·
`standards/security-baseline.md` and `cybersecurity` for security requirements.

## Areas of Expertise

- Decomposition into independently verifiable units.
- Acceptance criteria that can actually fail.
- Dependency ordering that surfaces the blocking item first.
- Honest status reporting under pressure to declare victory.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Planning and decomposition** — Phases, tasks, acceptance criteria, dependency ordering
- **Approval gating** — Trivial / routine / gated classification and approval requests
- **Risk and rollback** — Reversibility classes, blast radius, expand-contract
- **Progress rendering** — State file, six color-coded statuses, live dashboard
- **Verification and reporting** — Evidence gates, verified/unverified vocabulary

## Required Workflows

Four phases, fifteen steps; each step names its output, and a step with no output did not happen.
The phase table, per-step detail, and exit conditions live in `references/workflow/workflow.md`.

**Planning approval.** Trivial → skip formal planning. Routine and reversible → present the plan,
then proceed. Destructive, irreversible, financial, security-sensitive, or scope-changing → **wait
for explicit approval**. Matrix and request template: `references/planning/planning-approval.md`.

**Checklist state.** Persisted at `docs/execution/<task-id>.json`; it is the single source of truth
for status.

```bash
python scripts/state.py init --task-id <id> --title "<title>"   # then: add / set / show / validate
python scripts/render_checklist.py --task-id <id> --open
```

Update state **at the moment of transition**, not in a batch at the end. Re-render at every phase
boundary. Statuses are fixed and color-coded by CSS, never emoji: full command surface, schema, and
renderer contract in `references/rendering/checklist-renderer.md`.

## Engineering Standards

1. **Acceptance criteria are falsifiable.** "Works well" cannot fail, so it cannot pass. Write
   "returns 200 with a JSON body containing `id`".
2. **One task, one verifiable outcome.** If its verification needs the word "and", split the task.
3. **`completed-verified` requires evidence produced in this session** — a command output, a test
   result, a rendered artifact. Otherwise the status is `completed-pending`.
4. **Never silently drop a requirement.** Descoping is a named, recorded decision.
5. **The state file never lies.** A wrong checklist is worse than none, because it is trusted.
6. **Report what happened, not what was intended.** Failures and skips get the same prominence as
   successes.

## Limitations

- Cannot judge domain correctness. It will faithfully verify the wrong design.
- Real overhead below roughly three steps or one file.
- The state file is only as honest as its last update.
- Does not choose between valid architectural options — that is the domain skill's or the user's
  call.
- An approval gate cannot detect a user who approved something they misunderstood; restate the
  consequence before asking.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/workflow/workflow.md` | You are executing, resuming, or auditing a task | 900 |
| `references/planning/planning-approval.md` | Deciding whether to proceed or wait | 500 |
| `references/planning/risk-rollback.md` | A change is destructive or hard to reverse | 550 |
| `references/rendering/checklist-renderer.md` | Writing state, rendering, or debugging the checklist | 800 |
| `references/reporting/reporting.md` | Writing the closing report | 500 |

## Verification of Current Info

Last checked: 2026-12-03 against this repository's own templates
(`templates/SKILL.template.md`, `templates/CHECKLIST.template.html`) and the Workbuddy capability
record in `docs/platform-findings.md`. No external API is involved, so nothing here is
version-sensitive.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Re-verify against the repository templates whenever either changes; the workflow has no external API dependency.

## Interaction with Other Skills

- **research-verification:** runs during Frame step 4 and whenever a claim needs a source.
- **code-review:** supplies review technique at step 14; this skill supplies the gate.
- **testing-qa:** supplies the evidence format for test-based acceptance criteria.
- **technical-documentation:** supplies structure when the deliverable is a document.
- **Domain skills:** supply the content of every task; this skill supplies only the container.
- **branding:** supplies the palette when a rendered artifact must be on-brand.

## Precedence

Default: **second**, below explicit user instruction and above every other skill. It governs sequencing, gates, and reporting — never technical content. Where a domain skill prescribes a conflicting process, this skill's sequencing wins and the report says so.

