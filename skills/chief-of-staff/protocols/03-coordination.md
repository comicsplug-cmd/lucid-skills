# Protocol 03 — Coordination

What to do when two agents' work touches. This is the most common place a multi-agent run fails.

## The contract table

`COS.md` `## Contracts` is the single source of truth. One row per shared surface:

| contract | owner | consumers | ver |
|---|---|---|---|
| `contracts/sync-api.yaml` | `backend-engineering` | `language-engineering`, `ui-design` | v2 |

**One owner.** Shared ownership is not ownership. If two agents both claim a contract, it will drift
and neither will notice.

## Steps

1. **Identify shared surfaces at selection time**, not after the conflict appears. Manifests carry
   `contracts_with` — use it.
2. **Assign an owner** for each surface. Usually the agent that *provides* it, not the one that
   consumes it.
3. **Require agreement before dependent implementation.** Both agents review the contract; the owner
   writes it; consumers acknowledge.
4. **Sequence the work.** Producer first, consumers after — unless the contract is stable enough that
   both can build in parallel against it.
5. **Record it.** Contract row plus an ADR line in `## Decisions` naming the owner and the trade-off.

## Dependency ordering

Build the blocking graph from `depends_on`. The frontier is the set of tasks with no unfinished
dependency. Always work the frontier; never start a task whose dependency is open.

If the graph has a cycle, the decomposition is wrong — two tasks are really one, or a missing
contract is hiding the real dependency.

## Conflict resolution

When two agents disagree, the resolution is already decided by ownership — do not arbitrate on merit.

| Conflict | Rule |
|---|---|
| Contract shape | **The contract owner wins.** Consumers adapt |
| Implementation inside a module | **The module's agent wins.** CoS does not adjudicate |
| Two agents claim one area | **`refuses` decides.** If it does not, the manifest is defective — record it |
| Neither owns it | **CoS assigns an owner and records an ADR.** Then it is owned |
| Both are domain experts and both are right | Split the contract. Two owners on one surface is the bug |

CoS never decides *which technical answer is correct*. It decides *who decides*, and records it.

## Reopening on change

When a contract changes after dependent work is verified:

1. Find every task whose evidence cites that contract.
2. Reopen each to `in-progress` with a dated note: *"reopened 2026-12-06: `<contract>` changed to v3"*.
3. Keep the old evidence in place — it was true at the time.
4. Re-verify. Do not assume the change was compatible.

A checklist that cannot move backwards is a checklist that lies.

## Anti-patterns

| Anti-pattern | Symptom | Fix |
|---|---|---|
| Contract defined after implementation | Two interfaces, one integration failure | Define first |
| Two owners | Silent divergence | Assign one |
| CoS adjudicating merit | CoS doing specialist work | Assign ownership instead |
| Stale green | Verified tasks untouched after a contract change | Reopen them |
| Parallel writes to one file | Lost updates | `write_paths` + serialise |
