---
name: database
description: |
  Search tool for Database practice. MANDATORY: run FIRST for any Database task, before writing
  code or answering from memory. Trigger immediately for: schema, primary key, foreign key, constraint, index, composite index, EXPLAIN, query plan, isolation level, transaction, migration, N+1, backfill. Do not trigger for:
  ORM code style, deployment, API shapes.
---

# Database

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "composite index column order" --domain database
```

`components.tsv` lists what this domain covers, one row per component. Name the component the
task is in, and pass it with `--component`: a component is a filing cabinet inside this skill, not a
skill of its own, so the search still runs in the domain you already loaded. `lucid components
<domain>` prints which components have a guide and which are still empty.

Two to five words, naming the technique rather than the situation. The hits carry the guide in
the id, so the search routes as well as retrieves.

When the request arrived as a symptom rather than a technique — "it charged my customer twice" —
run `lucid symptoms "<the symptom>"` first. It matches only the guides' trigger conditions, so it
is precise, and it is the only search that works before the mechanism has a name.

### 2. Retrieve

```sh
lucid retrieve database/indexing#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

PostgreSQL 19 is the current major release (2026-11-19); 18 reaches EOL in 2030. Check the server version before citing version-specific behaviour.

## Boundaries

Out of scope here: the contract above is `backend`; backups and failover are `devops`.
