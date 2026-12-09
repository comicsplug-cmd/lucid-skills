---
id: persistence
component: persistence
domain: android
summary: Export the schema, write a migration, and never ship destructive fallback.
load_when: Adding or changing a table, or a release needs to change stored data — "the data vanishes when I reopen the app".
bends_when: the user skips three versions — Room runs every migration in order, and one destructive step loses the data
sources: [room, proandroiddev, android-weekly]
verified: 2026-12-07
recheck_by: 2027-12-07
---

## Principles

**A migration is a claim about every version before it.** A user skipping three releases runs every
migration in order, so one destructive step erases data no matter how careful the latest one was. →
Write each migration as if the user came from the oldest supported version, and test the chain rather
than the last hop.

**A schema you cannot reconstruct is a migration you cannot test.** The previous schema lives only in
the exported JSON; without it the migration test has no database to open. → Commit the exported schema
per version so the upgrade path is reproducible.

**A destructive fallback converts a loud failure into a silent loss.**
`fallbackToDestructiveMigration()` turns a missing migration into data deletion instead of a crash that
would be caught before release. → Reserve it for debug builds, and make a missing migration a test
failure in release.

**A shape change and its backfill have different lifetimes.** Adding a required column in one release
forces every reader to handle null until the data is filled. → Add nullable, backfill, then tighten in a
later release — or backfill inside the migration that adds the column.

**Settings are a small database, not a shortcut.** SharedPreferences blocks on first read and has no
transactional update, so a settings read stalls startup and a multi-key write can land halfway. → Use
DataStore, where reads are asynchronous and updates are atomic.

## What good looks like

Every schema version has a migration that has been run against a real previous database, the exported
schema is in version control, and a test fails if a migration is missing. Data survives the upgrade.

## How to

1. **Export the schema and commit it.** `room.schemaLocation` writes a JSON per version; the migration
   test needs it, and its absence is why the test is usually skipped.
2. **Write the migration, do not regenerate.** `fallbackToDestructiveMigration()` deletes user data on
   upgrade. It is acceptable for a debug build and never for a release.
3. **Test the migration with the real old schema.** `MigrationTestHelper` opens the previous version,
   inserts rows, migrates, and asserts the rows are intact. A migration that only compiles is untested.
4. **Change additively first, remove later.** Add a nullable column, backfill, ship, then make it
   required in a following release. A single release that adds and requires a column must backfill in
   the migration.
5. **Keep the entity and the wire model separate** when the API can change independently. Sharing one
   class couples a server rename to a database migration.
6. **Use DataStore, not SharedPreferences**, for settings. SharedPreferences blocks on first read and
   has no transactional update.

## Worked example

```kotlin
val MIGRATION_4_5 = object : Migration(4, 5) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL("ALTER TABLE orders ADD COLUMN channel TEXT")
        db.execSQL("UPDATE orders SET channel = 'web' WHERE channel IS NULL")
        db.execSQL("CREATE INDEX index_orders_channel ON orders(channel)")
    }
}
```

The backfill is the load-bearing line. Adding a nullable column and leaving it null means every
reader handles a case that should not exist.

## Variations

- **Large tables** — an `UPDATE` over millions of rows blocks the upgrade. Do it in batches, or accept
  nulls and backfill in the background with a flag.
- **Renames** — SQLite `ALTER TABLE ... RENAME COLUMN` works on modern versions; older ones need
  create-copy-drop. Check the minimum SQLite version on your `minSdk`.
- **Multi-process** — two processes opening the same database need the same migration and a
  single-writer discipline. Prefer one process.
- **Encrypted storage** — SQLCipher or equivalent changes the migration API surface; test the upgrade
  path with encryption enabled, since that is the combination that breaks.

## Where this bends

Assumes one upgrade at a time. Skipping three versions runs every migration in order, and one destructive step loses the data. `room`

## Signals you got it wrong

- `fallbackToDestructiveMigration()` in a release build.
- A schema version bumped with no migration, and a crash on upgrade only.
- No exported schema in the repository, so no migration test.
- An entity class with `@SerializedName` on it, coupling the database to the API.
