# Reference Index — Software Architecture

The index is `SKILL.md`. This file is the map. Nothing here is loaded automatically.

## Areas

| Area | Directory | Files | Covers | ~Tokens |
|---|---|---|---|---|
| decomposition | `references/decomposition/` | 1 | split drivers, monolith-first staging, bounded contexts, distributed-monolith smells | 900 |
| boundaries | `references/boundaries/` | 1 | change-frequency test, cohesion and coupling, ownership, shared surfaces, moving a boundary | 850 |
| contracts | `references/contracts/` | 1 | contract anatomy, HTTP/event/module examples, versioning, contract tests | 950 |
| quality-attributes | `references/quality-attributes/` | 1 | attribute table, scenario format, tactic costs, trade-off table | 800 |
| decision-records | `references/decision-records/` | 1 | ADR format, status values, index, review, agent interaction | 800 |
| migration | `references/migration/` | 1 | expand-migrate-contract, worked examples, cutover checklist | 850 |

Total: **~5150 tokens** across 6 files in 6 subdomains.

## Files

| File | Load when |
|---|---|
| `references/decomposition/service-splitting.md` | Proposing or reviewing a split |
| `references/boundaries/where-boundaries-fall.md` | Deciding where a seam goes |
| `references/contracts/contract-anatomy.md` | Defining or arbitrating an interface |
| `references/quality-attributes/tradeoff-analysis.md` | Choosing what a design optimises |
| `references/decision-records/adr-practice.md` | Recording or reading a decision |
| `references/migration/expand-migrate-contract.md` | Changing a schema, contract, or boundary |

## Loading rule

Contracts first for any cross-agent work — it is the artifact everything else hangs from. Decomposition
and boundaries load together when a split is proposed. Migration loads only when something live is
changing shape.
