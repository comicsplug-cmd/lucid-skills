---
id: backup
component: backup
domain: database
summary: Take the base backup and the WAL, then prove the restore on a machine that is not the primary.
load_when: Setting up or auditing database backups — "we have backups, but nobody has restored one".
bends_when: the restore is faster than the target but the verification is not — a restore nobody checked is a hypothesis
sources: [pg-docs, percona]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A backup is a hypothesis until it has been restored.** The job exiting zero proves a file was written, not that the file can be read back into a working database. → Restore to scratch on a schedule and record the result.

**RTO is a measurement, not an intention.** Restore time grows with data volume and depends on the hardware doing the restore, so an estimate from an idle box is not a number the business can rely on. → Time the drill on hardware like production and write it down.

**A second copy of the same failure is not a backup.** WAL on the data volume and a snapshot on the same disk die together with the primary. → Archive off the machine and off-site.

**RPO defines the shape of the backup, not the reverse.** A nightly dump can only ever return yesterday, so a business that accepts five minutes of loss needs continuous WAL. → Write the two objectives before choosing the mechanism.

**A window you cannot test is not a window.** A missing WAL segment silently truncates recovery to the last good segment, and the gap appears at the moment of need. → Verify archive continuity and exercise the oldest retained backup.

## What good looks like

Recovery is defined by two numbers the business agreed to — how much data may be lost and how long recovery may take — and the backups are measured against both. A restore has been performed, timed, and written down within the last quarter.

## How to

1. Write the two numbers first: recovery point objective (how much data you accept losing) and recovery time objective (how long the restore may take). Every decision below follows from them.
2. Take a base backup plus continuous WAL archiving for point-in-time recovery. A nightly `pg_dump` alone gives you yesterday, and only yesterday.
3. Archive WAL off the primary machine. A WAL archive on the same volume as the data is not a backup, it is a second copy of the same failure.
4. Encrypt and store off-site, with a retention schedule that matches the RPO — 30 daily, 12 monthly, and a restore test that uses the oldest.
5. Restore into a scratch environment on a schedule. `pg_basebackup` plus `recovery_target_time` until the row count matches; a backup that has never been read is a hypothesis.
6. Time the restore. The RTO is a measurement, not an intention, and it grows as the database grows.
7. Verify the archive is complete: a missing WAL segment silently truncates the recoverable window to the last good segment.

## Worked example

```
base backup      02:00 daily, to object storage, encrypted
WAL archive      continuous, 60s timeout, to the same bucket, separate prefix
retention        30 daily / 12 monthly
restore drill    first Tuesday monthly, timed, recorded in the runbook
```

The drill is the part that converts the other three lines into a capability.

## Variations

- **Logical dumps** (`pg_dump`) survive version upgrades and restore single tables; they are slow to restore and cannot do point-in-time.
- **Physical base backups** restore faster and support PITR, but tie you to the same major version and architecture.
- **Managed snapshots** are cheap and fast until you need a point in time between two of them; check whether PITR is included or an add-on.
- **Replicas are not backups** — a `DROP TABLE` replicates in milliseconds.

## Where this bends

Assumes the restore was verified. A restore nobody checked is a hypothesis, and the time it took is not the time it takes. `percona`

## Signals you got it wrong

- Backups exist, and the last restore attempt was eighteen months ago.
- WAL archived to the same disk as the data directory.
- A retention policy that deletes the monthly before the yearly is taken.
- Restore time measured on an idle staging box, not on hardware like production.
- A backup job that reports success because the command exited zero, with no size or checksum check.
