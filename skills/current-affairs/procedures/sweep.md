# Procedure — Sweep

Produce a bounded worklist of references that need re-verification.

## Steps

1. **Get the due list.**

   ```bash
   aiskill stale --due --json
   ```

   Returns skills past their window, each with `last_verified`, `days_over`, and the areas whose
   volatility makes them candidates.

2. **Rank.** `priority = days_over × volatility_weight × usage_weight`, where weights are
   `fast=3, slow=2, stable=1, advisory=3` and usage comes from how recently the skill was summoned.
   A cold agent ranks low even when it is old.

3. **Cut at the budget.** Default five skills per sweep, one proposal each. State the cut: *"12 due,
   5 swept, 7 deferred to next run."* A silent cap looks like completeness.

4. **For each skill, read the index.** `references/index.md` names which areas exist and which are
   version-sensitive. Do not sweep an area the index marks `stable` unless something specific
   prompted it.

5. **Hand each area to `propose.md`.** One area per proposal.

## Sweep record

Append to the sweep's own report, not to any skill:

```markdown
## Sweep 2026-12-06
- Due: 12 · Swept: 5 · Deferred: 7
- language-engineering · references/languages/rust/tokio/ · fast · 41 days over → proposal 2026-12-06-tokio-1.42
- database-engineering · references/engines/postgres/ · slow · 12 days over → no change found
- software-architecture · all areas unbuilt → escalated (structural gap, not currency)
```

"No change found" is a valid and valuable outcome. It is what advances `last_verified` for an area
that was checked and found accurate — record it, and let the agent's verdict close it.

## What not to sweep

- Areas marked `stable` with no specific trigger.
- Agents with `status: unbuilt` — there is nothing to verify.
- `wiki/` — earned knowledge, not external fact.
- Anything inside a project directory.

## Failure

If research cannot reach an authoritative source, that is not a proposal — it is a note in the sweep
report. Do not propose a claim on the strength of a secondary summary.
