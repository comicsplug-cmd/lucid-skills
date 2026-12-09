---
id: concurrency-control
component: concurrency
domain: backend
summary: Make the second writer detect the conflict, and hand it the current state rather than overwriting it.
load_when: Two people can edit the same record — "the last save wins and we lost the other person's changes".
bends_when: the client sends the whole object back — field-level merging is then impossible and the conflict is unresolvable
sources: [rfc9110, husseinnasser]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A lost update is invisible to both writers.** Each writer's read was correct when it happened; the overwrite only becomes wrong in the interval between the read and the write. → Put the check in the write itself, comparing the version that was read.

**A conflict response without current state is a conflict that loses the edit.** Telling a client to refetch discards the unsaved change it was holding. → Return the current representation with 409 or 412 so the merge can happen at the client.

**A lock outlives the process that took it.** A crashed holder cannot release a row lock or renew a lease, so the next writer waits on a dead owner. → Give every lock a timeout or a fencing token that invalidates the stale holder.

**The request shape decides whether a write can be lost.** A whole-object write cannot preserve a field the sender never saw; a field-level patch can. → Send the fields that changed and keep the version check as the backstop.

## What good looks like

A write that would overwrite someone else's change is refused and reported. The client receives the current representation, so the user can merge instead of retyping. The check costs one column and one comparison.

## How to

1. Keep a version column and compare it on write: `UPDATE doc SET body = ?, version = version + 1 WHERE id = ? AND version = ?`. An affected-row count of 0 is the conflict.
2. Return `409 Conflict` or `412 Precondition Failed` with the current resource in the body. A bare error makes the client refetch and lose the user's edit anyway.
3. Use HTTP's own mechanism where the API is resource-shaped: `ETag` on `GET`, `If-Match` on `PUT`, and `412` when the tag no longer matches. `If-Unmodified-Since` is the weaker date-based variant.
4. Treat last-write-wins as a decision. It is fine for a preference toggle and unacceptable for a record two people edit.
5. Choose optimistic locking for low contention and `SELECT … FOR UPDATE` for short, hot critical sections. Both need a lock timeout, or one slow transaction blocks the row forever.
6. Keep read-modify-write inside one transaction or one atomic statement. A read in one request and a write in the next is where the update is lost, no matter how the write is guarded.
7. On conflict, have the client re-read and reapply — a blind retry of the same payload produces the same conflict or, worse, succeeds against stale data.

## Worked example

```sql
UPDATE document
   SET body = $1, version = version + 1
 WHERE id = $2 AND version = $3;
-- 0 rows → 409 with the current row
```

## Variations

- **Merge patches** (`PATCH` with JSON Merge Patch) reduce conflicts by sending only changed fields; they do not remove the need for a version check.
- **Distributed locks** need a fencing token, or a client that paused can still write after its lock expired.
- **Event-sourced aggregates** conflict on the expected version of the stream, which is the same idea with the version living in the event log.
- **CRDTs** remove the conflict by making writes commutative; the cost is a data model that must support it.

## Where this bends

Assumes the client sends the fields it changed. Where it sends the whole object, field-level merging is impossible and the conflict is unresolvable. `rfc9110`

## Signals you got it wrong

- A version column that is incremented but never compared.
- A `PUT` that replaces the whole resource from a form loaded ten minutes ago.
- A lock acquired with no timeout, and a row that stays locked after a crash.
- A retry helper that resends the same body on `409`.
- Two admin screens editing the same settings, each saving the full object.
