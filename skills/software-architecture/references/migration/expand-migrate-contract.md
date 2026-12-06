# Expand, Migrate, Contract

## Why not a cutover

A single irreversible cutover has one failure mode: it fails, and the rollback is another cutover. The
three-phase pattern makes every step reversible until the last one.

```
1. EXPAND    add the new shape; both shapes work
2. MIGRATE   move data and traffic; old shape still works
3. CONTRACT  remove the old shape, once nothing uses it
```

Each phase ships separately, is observable, and can be paused.

## Worked example — splitting a column

| Phase | Change | Reversible? |
|---|---|---|
| Expand | Add `amount_minor` and `currency`; write to both old `amount` and new columns | Yes — drop new columns |
| Migrate | Backfill from `amount`; read from new columns, fall back to old | Yes — flip the read flag |
| Contract | Stop writing `amount`; drop it after a quiet period | No — needs the backup |

## Worked example — moving a service boundary

| Phase | Change | Rollback |
|---|---|---|
| Expand | New service exposes the contract; callers can route to it behind a flag | Turn the flag off |
| Migrate | Shift traffic 1% → 10% → 50% → 100%, comparing results | Shift back |
| Contract | Remove the old code path and the flag | Restore from the release |

## Data migration rules

| Rule | Reason |
|---|---|
| Backfill in batches, resumable, idempotent | A failed backfill must not require a restart from zero |
| Never backfill in the same transaction as the deploy | Locks, timeouts, and a deploy that hangs |
| Dual-write during expand, single-write after migrate | Avoids divergence windows |
| Compare counts and checksums before contract | "It looked fine" is not evidence |
| Keep the old column readable until the contract phase | Read fallbacks are what make rollback possible |

## Dual-write, honestly

Dual-write is a temporary bridge, not a design.

- Write order matters: write the old shape first, then the new, or the reverse — decide which failure
  is survivable and state it.
- Divergence is expected. Reconcile on a schedule and report the delta.
- A dual-write that lasts more than a quarter has become the architecture; either finish the migration
  or accept the cost explicitly.

## Cutover checklist

- [ ] Both shapes are live and tested in production
- [ ] Backfill complete, with counts and checksums recorded
- [ ] Read path switched and observed for a full business cycle
- [ ] No code path still writes the old shape (grep, not memory)
- [ ] Rollback rehearsed, with the exact command or flag
- [ ] Contract phase scheduled, with a named owner
- [ ] Downstream consumers notified of the deprecation date
- [ ] Old shape removal tracked as its own task, not assumed

## Migration as a contract change

A migration is a contract change with a clock. That means:

1. The new contract is defined **before** the expand phase.
2. Consumers are told the deprecation window at the expand phase, not at the contract phase.
3. The contract phase is a separate ADR-worthy decision if it removes a public surface.

## Failure modes

| Failure | Cause | Prevention |
|---|---|---|
| Two sources of truth forever | Migration never reaches contract | Schedule contract as a task with an owner |
| Silent divergence | Dual-write without reconciliation | Scheduled compare with a reported delta |
| Rollback impossible | Old column dropped early | Contract only after a quiet period |
| Half-migrated rows | Backfill not idempotent | Batch with a resume marker |
| Flag debt | Feature flags never removed | Every flag has an expiry date at creation |
