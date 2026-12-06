# Where a Boundary Falls

## The change-frequency test

Place a boundary where the **rate and reason for change** differ. This is the only test that survives
contact with a real codebase.

| Observation | Boundary? |
|---|---|
| Two modules change in the same commit, every time | No — merge them |
| Two modules change for different stakeholders | Yes |
| One module changes weekly, the other yearly | Yes, if the weekly one is also independently deployable |
| Two modules share a data structure that changes often | Not until the structure is stabilised or duplicated |

A boundary that separates things that always change together is pure overhead: every change becomes two
changes plus a version bump.

## Cohesion and coupling, in practice

| Want | Not |
|---|---|
| High cohesion: one module, one reason to change | A module that changes for five stakeholders |
| Low coupling: few, explicit dependencies | Few dependencies achieved by sharing a global |
| Explicit contracts at the seam | Implicit coupling through a shared table |
| Stable dependencies | Depending on the module that changes most |

Coupling is not measured by the number of imports. It is measured by **how often a change in one place
forces a change in another**. Count that from git history, not from a diagram.

## Ownership

| Model | Works when | Fails when |
|---|---|---|
| One owner per module | Always | Never — this is the default |
| Shared ownership by a team | The team is small and co-located in time | Two teams, two priorities, one backlog |
| Platform team owns the seam | Many consumers, one provider | The platform team becomes a bottleneck |
| No owner | Never | Always |

A boundary without an owner is a boundary that will be crossed. Record the owner as an agent id or a
team, not as "the backend team" in prose.

## Shared surfaces

The expensive boundaries are the shared ones: a database, a schema, a library, a queue, an auth token.

| Shared surface | Safer arrangement |
|---|---|
| Database tables | One writer; others read through a contract or a replica |
| Domain model library | Duplicate the small parts; version the rest |
| Event schema | Schema registry, additive changes only |
| Auth token claims | Versioned claims; consumers tolerate unknown fields |
| Config keys | Namespaced per owner; unknown keys ignored |

Rule of thumb: **share the contract, not the representation.**

## Boundary smells

| Smell | Meaning | Fix |
|---|---|---|
| "Chatty" interface: 12 calls to render one screen | Boundary in the wrong place | Move the composition to the provider |
| Circular dependency between modules | Two boundaries that are one | Merge, or extract the shared core |
| A "common" module everyone imports and everyone edits | No ownership | Split by consumer, or make it a versioned library |
| Feature flag per call site to hide a bad contract | The contract is wrong | Fix the contract; flags are for rollout |
| Tests that need three modules to run | Coupling through test fixtures | Contract tests per module |

## Moving a boundary

Boundaries move. Plan for it, or the move happens as an incident.

1. **State the trigger** — what evidence would justify moving it (change collisions, scaling data,
   ownership change).
2. **Keep the contract stable** while the implementation moves behind it.
3. **Duplicate before you delete** — a new path proven in production, then remove the old.
4. **Re-run the change-frequency test** after the move; if collisions did not drop, the new boundary is
   also wrong.

## The one-page boundary record

```markdown
Boundary:      [name]
Owns:          [capability, data, contract]
Does not own:  [what it must not reach into]
Owner:         [agent or team]
Changes when:  [the stakeholders and cadence]
Contract:      [link to the contract, not a copy]
Move trigger:  [what would justify redrawing it]
```
