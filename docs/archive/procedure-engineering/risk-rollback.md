# Risk and Rollback

Only needed when a change is hard to undo. For routine reversible work, skip this file — writing a
risk register for a CSS tweak is the ceremony that makes people stop reading risk registers.

## Classify before you build

| Class | Test | Required artifact |
|---|---|---|
| **Reversible** | One command returns the previous state | None |
| **Recoverable** | Data or state changes, but a tested restore path exists | Rollback plan, tested |
| **Irreversible** | Cannot be undone with available tooling | Written approval + rollback plan + mitigation |

The distinction that matters is not "how bad is it if it goes wrong" but "can I get back".

## Risk register

Record per risk, in the state file's `risks` array:

```json
{"risk": "migration locks the events table", "likelihood": "medium",
 "impact": "high", "mitigation": "run online, 100-row batches, 5s sleep",
 "detection": "pg_stat_activity shows lock wait > 30s"}
```

- **likelihood** and **impact**: low / medium / high. No false precision — a 1–5 scale invites
  arguments about whether something is a 3 or a 4.
- **mitigation**: what reduces likelihood or impact. "Be careful" is not a mitigation.
- **detection**: how you would know it is happening, while it is happening.

## Blast radius

Answer four questions before a gated change:

1. **What breaks if this fails halfway?** A partial migration is worse than no migration.
2. **Who notices, and how fast?** If nobody notices for a week, detection is the gap to fix first.
3. **What is the data loss ceiling?** In rows, minutes, or currency. A number, not an adjective.
4. **What else depends on this?** Consumers of an interface, downstream jobs, cached clients,
   external integrations that cannot be redeployed on your schedule.

## Rollback plan patterns

| Change | Rollback |
|---|---|
| Code deploy | Redeploy previous artifact; keep the last two deployable at all times |
| Schema add | Drop the new column/table — cheap, so prefer additive changes |
| Schema change in place | **Do not.** Add new, dual-write, backfill, switch reads, remove old |
| Data backfill | Idempotent script + a reverse script; snapshot before the first run |
| Config / flags | Keep the old value retrievable; flags are the cheapest rollback that exists |
| Dependency upgrade | Pin the previous version; verify the lockfile diff |
| Infra change | `terraform plan` reviewed before apply; state backed up; changes split small |

**Expand–contract** is the default for anything touching live data: add the new shape, write both,
migrate readers, then remove the old shape in a later release. It costs one extra release and
removes the need for a heroic rollback.

## Before executing a gated change

- [ ] Rollback written, and **executed once** in a non-production environment, or explicitly
      marked untested with the reason.
- [ ] Backup or snapshot taken, and the restore path verified — an unverified backup is a hope.
- [ ] A go/no-go signal defined: what you will look at 5 minutes after the change.
- [ ] Approval recorded in the state file (`approval: gated-approved`).
- [ ] The person who will be paged knows the change is happening.

## During

Watch the go/no-go signal, not the dashboard in general. If it crosses the threshold, roll back
first and diagnose after — a rollback you talk yourself out of is how a small incident becomes a
long one.
