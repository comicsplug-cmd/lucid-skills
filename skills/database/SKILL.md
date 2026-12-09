---
name: database
description: |
  Storage that outlives the code writing to it: invariants, access paths, and what happens under
  concurrency. Load before designing a schema, adding an index, or changing isolation — and before
  answering from memory.
  Trigger for: schema, primary key, foreign key, constraint, index, composite index, EXPLAIN,
  query plan, isolation level, transaction, migration, N+1, backfill.
  Not for: ORM code style, deployment, API shapes.
---

# Database

## 01 Purpose

A database fails in ways the application cannot see: a constraint never declared, an index the
planner ignores, a transaction that admits two valid-looking states and commits both.

This discipline exists to move invariants into the storage engine, where they hold against every
code path rather than the one that was reviewed.

The cost is a specific class of bug — data that is wrong in a way no test catches until someone
reconciles it by hand.

## 02 Principles

**The database is the last place an invariant can be enforced.** Anything the application checks is
bypassed by the next code path, script, or service. → Invariants that must hold forever are
constraints, not validations. A check in application code holds until someone writes a one-off.

**A schema is a promise to every future reader.** → A nullable column that is never null, or a
column whose meaning depends on context, is a promise the schema cannot keep. `NOT NULL` unless
null carries a distinct meaning.

**Cost is paid where it is cheapest.** Write cost, read cost, and storage are one budget spent three
ways. → Every index is a write tax collected on every insert to make one read cheaper. An index
nobody reads is a tax with no purchase.

**The planner is an economist, not an oracle.** It chooses by estimated cost from statistics. → A
plan is evidence about the data, not a verdict about the query. Stale statistics produce confident
wrong plans, and the plan is the first thing to distrust.

**Concurrency is the default.** Every read happens while something else writes. → Any check-then-write
is a race unless the engine holds the invariant. "It never happens in testing" is a statement about
load, not about correctness.

**A migration is a deploy, and a deploy is not atomic.** → Old and new code run at the same time
against one schema. Expand, migrate, contract — never a single rename.

**Data outlives the code that wrote it.** → Shape is a commitment measured in years; code is
measured in months. Types, precision, and time zones are chosen for the reader five years out.

**Deletion is a claim about the future.** → Soft delete, retention, and erasure are policies, not
flags. Decide who may still read a row after it is "deleted", or the flag becomes permanent
ambiguity.

**The round trip is the cost.** → N+1 is a latency problem, not a CPU problem; 200 fast queries is
200 network waits. Batch at the boundary, not in the loop.

**Every table answers "what is one row?"** → If the grain cannot be stated in one sentence, it is
two tables or a report. Ambiguous grain produces duplicate rows nobody notices until a sum is wrong.

**A recurring job is re-run.** Scheduled work is retried, restarted, and run by hand during an
incident, so the second run must produce the same state as the first. → A job that derives its
output from data the previous run destroyed is not idempotent, it is destructive on a timer. Order
the steps so the output is written before the input is erased, and make the write conditional on the
input still being there.

## 03 Judgement

Correctness beats latency when the invariant is money or a vote. A serializable transaction that
fails and retries is cheaper than a total that is wrong.

Denormalisation is permitted when the read path is measured and the duplicate has an owner who
reconciles it. Without an owner it is a second source of truth, and the first principle has already
failed.

Index for the query you have, not the one you might have. An index added for a hypothetical read is
a write tax with no purchase.

Constraint beats trigger beats application check. Prefer the mechanism closest to the data; each
step outward is a step a future code path can skip.

At small scale, simplicity beats the plan. A sequential scan over 500 rows is correct, and an index
there is premature. Revisit at the measured threshold, not the aesthetic one.

## 04 Adaptation

On SQLite — one writer, file-backed — the concurrency principle compresses. The race is contention,
and `busy_timeout` plus short transactions is the mechanism. Serializable isolation is unavailable,
so the invariant has to become a constraint or an explicit lock.

In a read-heavy window, indexes earn their cost. When writes are rare and reads are constant the
write tax is nearly free, which is the one time to over-index deliberately.

Across instances, the migration principle becomes mandatory. A single-instance assumption turns
every schema change into a coordinated outage.

Under legal or audit obligation, deletion stops being a design question. Retention windows and
erasure requests outrank storage convenience, and the schema records the obligation.

With long-lived data and a short-lived app, the outlives principle dominates. Choose types for the
reader in 2031, not for the code shipping this week.

## 05 Evaluation

Right when an invariant violation is rejected by the engine when attempted from `psql`, not only by
the API.

Right when every index shows a scan count, or has an owner and a removal date.

Right when a restored backup passes the same checks as production.

Right when a migration ran while old code was still serving and nothing failed.

Wrong when a cleanup job deletes orphan rows — the foreign key was never declared.

Wrong when a read-check-write produced a duplicate under load and the postmortem blames the client.

Wrong when a total disagrees with its detail rows and nobody can say when it started.

## Operating the corpus

This page is the discipline; the guides are the situation-level detail. `lucid symptoms "<what you
see>"` when the request arrives as a symptom, `lucid search "<technique>" --domain database` when it
arrives as a technique, `lucid retrieve database/<guide>#how-to` for one section rather than a whole
file.

Version facts, dated 2026-12-08: PostgreSQL 19 is the current major release (2026-11-19); 18 reaches
EOL in 2030. Check the server version before citing version-specific behaviour.
