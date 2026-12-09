---
id: risky-changes
component: risk
domain: code-review
summary: Review money, auth, data and concurrency changes differently from everything else — and say which kind you are reading.
load_when: Reviewing a diff that touches payments, permissions, migrations or shared state — "it's a small change, ship it".
bends_when: the risky change is a dependency upgrade — the diff is a lockfile and the risk is in a changelog nobody read
sources: [google-review, google-reviewer]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**Risk is a property of the failure mode, not the diff size.** Four lines that change a payment default can lose more than a nine-hundred-line refactor that touches nothing shared. → Classify by category first and read those diffs at full attention.

**The dangerous case is the default when the check is missing.** A check that exists can be inspected; an absent one is invisible in a diff about something else. → Ask what an unrecognised role, a partial failure, or a concurrent writer actually reaches.

**An upgrade moves the risk out of the diff.** A lockfile records which versions changed, not what the new versions do differently. → Read the changelog and trace the transitive additions it brought in.

## What good looks like

The reviewer knows which category the change belongs to before reading it, and the risky categories get a different review — the failure modes, the rollback, the test that proves it — rather than a faster version of the ordinary one.

## How to

1. Classify first: money, authentication and authorization, data and migrations, concurrency, and third-party trust boundaries. Everything else is ordinary.
2. Money: rounding, currency, idempotency, and what happens on a partial failure. A retried charge is a support ticket and a refund.
3. Auth: the default when the check is missing, not the check itself. Ask what a request without a token reaches, and whether the check is on the object or the collection.
4. Data: whether the migration is reversible, whether it locks a table, and whether the old code can run against the new schema during the deploy.
5. Concurrency: what happens when two requests arrive together. Look for a read-then-write without a version check, and for a lock with no timeout.
6. Ask for the rollback before approving. A change that cannot be reversed needs a flag, and a flag needs an owner.
7. Review these diffs at full attention and at a smaller size. A risky change bundled into a 900-line refactor is a risky change nobody reviewed.

## Worked example

```
− if (user.role == "admin")
+ if (user.role != "admin") return forbidden();
```

Same intent, opposite default. The second one denies an unrecognised role; the first one permits it.

## Variations

- **Dependency upgrades** are a risk category of their own: check the changelog for breaking changes and the lockfile for new transitive packages.
- **Feature flags** move risk from deploy time to flag-flip time, which is better only if someone owns the flag and removes it.
- **Infrastructure changes** carry the same review questions as migrations: what replaces what, and what happens during the transition.
- **Generated code** deserves a review of the generator's input, not the output.

## Where this bends

Assumes the risk is in the diff. A dependency upgrade is a lockfile, and the risk is in a changelog nobody read. `google-review`

## Signals you got it wrong

- A payment change approved in ninety seconds because the diff was four lines.
- An authorization check added inside a loop rather than on the query.
- A migration with no `down`, merged on a Friday.
- A "small" concurrency fix with no test that runs two writers.
- A risky change reviewed as part of a rename, in a diff nobody could read.
