# Usage Examples

Five compositions, each doubling as an integration test case. Activation is **explicit**: the user
names the skills, or the request matches a `description` closely enough that the skill fires.

Skills are named by **id** below (`ui-design`); the display name is what a user says ("UI Design").
Both resolve to the same skill — the id is the directory, the display name is the title.

Each case states what loads, in what order, what must be produced, and how to tell it worked. These are
the acceptance criteria for multi-skill activation — `tests/validate_system.py` checks that every skill
named here exists, and every file path referenced resolves.

---

## 1. Add a settings page to an existing app

> "Use `procedure-engineering`, `branding`, and `ui-design` to add an accessible settings page."

**Load order**

| Order | Skill | Why this order |
|---|---|---|
| 1 | `procedure-engineering` | The task has phases; nothing else starts until the plan exists |
| 2 | `branding` | Only if `brand/tokens.json` is absent. Checks first, scaffolds second |
| 3 | `ui-design` | Consumes tokens; produces layout and component states |

**Artifacts**

- `docs/execution/<task-id>.json` plus a rendered checklist.
- `brand/tokens.json`, `brand/guidelines.md`, `brand/voice.md` (if scaffolded).
- A page spec: regions, hierarchy, component states, breakpoints.

**Proof it worked**

- `python skills/branding/scripts/contrast_check.py brand/tokens.json` → all pairs pass.
- `python skills/ui-design/scripts/check_hardcoded_colors.py src --tokens brand/tokens.json` → clean.
- The checklist has no item in `not-started` and every `completed-verified` item cites evidence.

**Boundary under test:** §6 (visual system — branding supplies tokens, UI decides layout) and §8 (theme
implementation — the app maps tokens to custom properties, it does not invent values).

---

## 2. Fix a slow endpoint

> "Use `database` and `backend`. This endpoint takes 4 seconds."

**Load order**

| Order | Skill | Why |
|---|---|---|
| 1 | `backend` | Owns the contract: what latency is acceptable, and whether the shape is wrong |
| 2 | `database` | Owns the plan, the indexes, and the N+1 |

**Artifacts**

- `EXPLAIN (ANALYZE, BUFFERS)` before and after, quoted in the report.
- Index changes justified by an access pattern, not by a column name.
- A stated latency budget and the measured result against it.

**Proof it worked**

- The plan changes from `Seq Scan` to an index scan, or the N+1 drops to a constant query count.
- The measurement is in the report with the command that produced it.

**Boundary under test:** §9 (contract vs client) does not apply here; the relevant seam is `backend`
owning the budget and `database` owning the mechanism. A `database` skill that starts redesigning the API
response shape has overstepped.

---

## 3. Review a pull request that touches authentication

> "Use `code-review` and `cybersecurity` on this diff."

**Load order**

| Order | Skill | Why |
|---|---|---|
| 1 | `code-review` | Reading order, severity taxonomy, evidence gate |
| 2 | `cybersecurity` | Escalated because the diff touches authentication |

**Artifacts**

- Comments each carrying one severity: `blocker`, `major`, `minor`, `nit`, `question`.
- A decision: approve, or request changes with the blocker named.
- The security checklist applied to the trust boundary the diff crosses.

**Proof it worked**

- `python skills/code-review/scripts/review_scope.py --files <paths>` classifies the auth files as `high`
  and recommends `deep`.
- Every blocker names a consequence, not a preference.
- The approval states which commands were run and which parts were not reviewed.

**Boundary under test:** §2 (security principles — cybersecurity supplies the requirement, code-review
applies it) and §4 (final review — procedure owns the gate, code-review owns the technique).

---

## 4. Ship an LLM feature with an evaluation

> "Use `ai-ml`, `backend`, and `testing-qa` to add a summarisation endpoint."

**Load order**

| Order | Skill | Why |
|---|---|---|
| 1 | `procedure-engineering` | Four phases: eval set, prompt, endpoint, hardening. The plan comes first |
| 2 | `testing-qa` | Places the evaluation harness in the suite and decides what blocks a merge |
| 3 | `ai-ml` | Builds the eval set before tuning the prompt; designs the output contract |
| 4 | `backend` | Wraps it: endpoint, timeouts, idempotency, rate limit, observability |

**Artifacts**

- An eval set of 20–50 real cases in source control, with a frozen baseline.
- A prompt version recorded alongside the model name and parameters.
- A stated fallback for timeout, provider outage, and schema-invalid output.
- Token and cost budget per request.

**Proof it worked**

- The eval run is quoted: N cases, score, and the delta against the baseline.
- The endpoint returns a validated structured output, not parsed prose.
- A forced timeout produces the defined degraded behavior, not a 500.

**Boundary under test:** §1 (testing syntax vs strategy — `ai-ml` writes the eval, `testing-qa` decides
where it runs and what it gates) and §3 (research timing — the model's capability is verified, not
recalled).

---

## 5. Write the runbook for a new alert

> "Use `devops` and `technical-documentation` to document the queue-backlog alert."

**Load order**

| Order | Skill | Why |
|---|---|---|
| 1 | `devops` | Owns the procedure: what to check, what to scale, how to roll back |
| 2 | `technical-documentation` | Owns the structure: written for a tired person at 3am |

**Artifacts**

- A runbook with: what it means, check first, decide, mitigate, **what not to do**.
- The exact commands, verified to run.
- An owner and a next-review date.

**Proof it worked**

- Someone who did not write it can follow it under time pressure.
- The "what not to do" section names the tempting wrong action and why it is wrong.

**Boundary under test:** §5 (document structure — technical-documentation supplies the shape, `devops`
supplies the content, and `devops` wins on the commands).

---

## What these cases prove

| Requirement | Demonstrated by |
|---|---|
| Explicit activation | Every case names its skills in the request |
| Additive, ordered activation | Every case states a load order and why |
| Branding in every UI-facing composition | Case 1 |
| Boundaries hold | Each case names the seam under test |
| Verification is evidence-based | Each "proof" is a command or an observation, not a claim |
| No skill answers outside its scope | The "boundary under test" line names the overstep to watch for |

## Anti-patterns these cases rule out

- **Loading everything.** Naming five skills for a one-file change is not thoroughness; it is context
  pollution that outlives the task.
- **Skipping procedure on a multi-phase task.** Cases 1 and 4 are multi-phase; both start with the plan.
- **Branding by eye.** Case 1 requires the contrast checker, not a judgement.
- **Approving without running.** Case 3 forbids it explicitly.
- **Documenting what was not verified.** Case 5 requires the commands to run.
