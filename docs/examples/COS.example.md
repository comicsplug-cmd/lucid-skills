---
project: word-reader
objective: "Ship offline sync for saved chapters"
phase: build
status: active
approval: routine
execution_mode: spawn
created: 2026-12-06
updated: 2026-12-06
session: sess-a1f2
---

## Brief

**Outcome:** Chapters saved offline sync back to the server when connectivity returns, with no data
loss and no duplicate writes.

**Constraints:** Android 8+, no new backend service, existing SQLite schema stays.

**Done when:**
- [ ] A chapter saved in airplane mode appears on the server within 30s of reconnect
- [ ] 50-cycle save/disconnect/reconnect test produces 0 lost and 0 duplicate chapters
- [ ] Conflict on the same chapter surfaces a user-visible resolution choice

## Permissions

| Granted | Mode | Scope | Consequence accepted |
|---|---|---|---|
| 2026-12-06 | `spawn` | all domain agents | — |

## Tasks

```yaml
phases:
  - id: P1
    name: Frame
    tasks:
      - id: P1.1
        title: Record acceptance criteria
        owner: cos
        status: completed-verified
        accepts: three falsifiable criteria written before implementation
        evidence: recorded in Brief above
      - id: P1.2
        title: Define the sync contract
        owner: software-architecture
        status: completed-verified
        accepts: contract states shape, guarantees, non-guarantees, and one owner
        evidence: "contracts/sync-api.yaml v2 written; ADR-001 recorded"
  - id: P2
    name: Build
    tasks:
      - id: P2.1
        title: Sync engine with retry and conflict detection
        owner: language-engineering
        status: completed-pending
        accepts: 50-cycle test passes with 0 lost, 0 duplicate
        evidence: "cargo test -> 41 passed"
        depends_on: [P1.2]
      - id: P2.2
        title: Conflict resolution UI
        owner: ui-design
        status: blocked
        accepts: conflict state is visible and resolvable in one screen
        evidence: "waiting on P2.1 to expose the conflict payload"
        depends_on: [P2.1]
      - id: P2.3
        title: Schema migration for sync cursor
        owner: database-engineering
        status: in-progress
        accepts: migration is reversible and preserves existing rows
        evidence: ""
        depends_on: [P1.2]
  - id: P3
    name: Verify
    tasks:
      - id: P3.1
        title: Independent review of the sync engine
        owner: code-review
        status: not-started
        accepts: review covers correctness, retry semantics, and error paths
        evidence: ""
        depends_on: [P2.1]
      - id: P3.2
        title: Integration check
        owner: cos
        status: not-started
        accepts: all three Done-when criteria verified against the running system
        evidence: ""
        depends_on: [P2.1, P2.2, P2.3]
```

## Contracts

| contract | owner | consumers | ver |
|---|---|---|---|
| contracts/sync-api.yaml | software-architecture | language-engineering, ui-design | v2 |
| contracts/tokens.json | ui-design | ui-design | v1 |

## Decisions

- 2026-12-06 · SQLite over Postgres — offline-first is a hard requirement. Owner: database-engineering. ADR-001
- 2026-12-06 · Sync API returns 409 on conflict; the client resolves. Owner: software-architecture. ADR-002
- 2026-12-06 · **Scope added:** conflict resolution UI was not in the original brief. Requested by user after P1.1.

## Open

- **Blocked:** P2.2 waiting on P2.1 to expose the conflict payload.
- **Ask user:** should conflict resolution be automatic (last-write-wins) or always prompt?

## Archive

- P0.1 · language-engineering · completed-verified · repo scaffold and CI baseline, 2026-12-05
