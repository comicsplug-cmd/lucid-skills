# Protocol 01 — Selection

Choosing which agents to summon. This is a lookup, not a judgement call.

## Steps

1. **Read `registry/domains.yaml`.** One line per agent: `triggers`, `substrates`, `accepts`,
   `depth`, `status`.
2. **Match responsibility areas against `triggers` and `substrates`.** String containment. A request
   mentioning "cargo" matches `language-engineering`; a request mentioning "python" matches it via
   `substrates`.
3. **Filter by `accepts`.** If the work is "review", an agent whose `accepts` has no `review` is not a
   candidate, however well its triggers match.
4. **Check `depth`.** An agent whose depth in the needed area is `index-only` or `unbuilt` can still
   be summoned, but the brief must say the coverage is thin and the report is expected to say what is
   unverified.
5. **Read manifests only for candidates.** Not for all agents. If triggers produce more than three
   candidates, the request is under-scoped — return to `00-intake.md`.
6. **Choose the smallest sufficient set.** Every summoned agent must have a responsibility that no
   other summoned agent holds.
7. **Resolve overlaps using `refuses`.** Two agents claiming one area is a boundary bug; the
   `refuses` map names the owner. If it does not, that is a manifest defect — record it.

## Minimality test

For each candidate, ask: *if I drop this agent, which acceptance criterion becomes unachievable?*

- Has an answer → keep it.
- No answer → drop it.

Summoning a fifth agent "for coverage" costs a brief, a context, and a report to read. Three
well-briefed agents beat six hedged ones.

## Recording the decision

Selection is auditable. In `COS.md`, each task row names its `owner`. When two candidates tied and
one was chosen, add a `## Decisions` line saying why.

Determinism matters: the same request should select the same agents on a re-run. If it does not, the
triggers are too vague — fix the manifest, not the decision.

## Anti-patterns

| Anti-pattern | What it looks like | Fix |
|---|---|---|
| Summoning everything | Six agents on a two-agent task | Apply the minimality test |
| Summoning nothing | CoS writes the code itself | Stop; delegate or report the gap |
| Semantic matching | "This feels like a backend problem" | Match triggers, not vibes |
| Ignoring depth | Summoning for `unbuilt` work and expecting depth | State the gap in the brief |
| Silent overlap | Two agents both own the schema | Consult `refuses`; record the owner |

## Output

A list of `(agent, responsibility, task-id)` triples, written into `COS.md` `## Tasks` as
`not-started`. Then proceed to `02-delegation.md` — one brief per task.
