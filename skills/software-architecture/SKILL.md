---
id: software-architecture
name: software-architecture
display_name: "Software Architecture"
description: "System decomposition, boundaries, and interface contracts. Use when deciding how a system splits into modules or services, where a boundary should fall, what an interface contract is, which quality attribute a design optimises for, whether to adopt a pattern, or how to record a decision so it survives. Owns the contract table the Chief of Staff coordinates around. Does not write implementation code, design schemas, or choose deployment topology."
version: 0.1.0
family: engineering
platforms: [all]
depends_on: []
referenced_by: [chief-of-staff, backend-engineering, web-engineering]
last_verified: 2026-12-06
---

# Software Architecture

## Purpose

Make the structure of a system explicit enough that independent work can proceed without collision.
Architecture is the set of decisions that are expensive to reverse; this skill exists to name them,
record them, and keep them consistent.

## When to Activate

- Deciding how a system splits into modules, packages, or services.
- Deciding where a boundary falls, and who owns what across it.
- Defining an interface contract between two parties that will be built separately.
- Choosing which quality attribute a design optimises (and which it sacrifices).
- Evaluating whether to adopt a pattern, framework, or architectural style.
- Recording a decision as an ADR that later sessions will read.
- Adjudicating a disagreement about who owns a shared surface.

## When NOT to Activate

- Writing the implementation — that is `language-engineering` or the platform agent.
- Schema, indexes, query plans — that is `database-engineering`.
- API endpoint semantics, idempotency, retry policy — that is `backend-engineering`.
- Container, pipeline, or rollout topology — that is `devops-engineering`.
- Visual or interaction design — that is `ui-design` / `ux-design`.
- Threat modelling — that is `cybersecurity-engineering`.
- Test strategy — that is `qa-testing-engineering`.

## Scope

**Owns:** decomposition · boundary placement · **interface contracts** · quality-attribute
trade-offs · pattern adoption · architectural decision records · technical evolution and migration
sequencing · cross-domain contract arbitration.

**Defers to:** `language-engineering` for language-level structure and idiom ·
`database-engineering` for data modelling · `backend-engineering` for service behaviour ·
`devops-engineering` for deployment topology · `cybersecurity-engineering` for trust boundaries ·
`product-management` for scope and priorities.

## What a contract is

A contract is the smallest statement two independent builders must agree on before either can
proceed. It is not a design document and not an API reference. It has four parts:

1. **Shape** — the data, endpoint, or interface signature.
2. **Guarantees** — what the provider promises, including error behaviour.
3. **Non-guarantees** — what consumers must not rely on.
4. **Owner** — one agent, named. Shared ownership is not ownership.

If a proposed contract has no owner, it is not ready. If it has two, it will drift.

## Required Workflows

1. **Name the quality attributes first.** A design that optimises everything optimises nothing.
   State what is being traded away, not only what is being gained.
2. **Place boundaries where change is likely to differ.** A boundary that separates two things that
   always change together is pure overhead.
3. **Define contracts before dependent implementation starts.** Two agents building against an
   undefined interface will produce two interfaces.
4. **Assign exactly one owner per contract.** Record it in the project's contract table.
5. **Record the decision, not just the outcome.** An ADR states context, decision, and the
   alternatives rejected with reasons. Without the rejected alternatives, the decision will be
   re-litigated.
6. **Sequence migration as expand → migrate → contract.** Never a single irreversible cutover.
7. **Re-check contracts when scope changes.** A changed contract invalidates verified work
   downstream; say so rather than letting it pass.

## Engineering Standards

1. **Every irreversible decision gets an ADR.** Reversible ones do not need ceremony.
2. **One owner per contract**, named as an agent id.
3. **Contracts state non-guarantees.** What consumers must not assume is as important as what they
   may.
4. **Boundaries are justified by change frequency**, not by aesthetics or symmetry.
5. **No pattern without a named problem it solves.** A pattern adopted for familiarity is a cost.
6. **Trade-offs are stated in both directions.** "Faster, at the cost of X" — never "faster".
7. **Decomposition is revisable.** State what would cause the boundary to move.

## Limitations

- Cannot judge implementation quality inside a module; that is `code-review` and the domain agent.
- Cannot predict team or organisational constraints it has not been told.
- Cannot validate a contract against a system that does not exist yet.
- Architectural advice without stated quality attributes is opinion.

## Reference Index

See `references/index.md`. Areas: decomposition, boundaries, contracts, quality attributes,
decision records, migration.

## Verification of Current Info

Last checked: 2026-12-06. Architectural patterns are stable; framework- or platform-specific claims
belong to the platform agents and are not asserted here.

**Staleness rule.** More than **90 days** past `last_verified` requires re-verification before use.

## Interaction with Other Skills

- **chief-of-staff:** consumes the contract table; this skill supplies and arbitrates it.
- **backend-engineering / language-engineering:** implement against contracts defined here.
- **database-engineering:** owns the data contract's schema side.
- **devops-engineering:** owns the deployment contract.
- **technical-documentation:** records the ADRs this skill decides.

## Precedence

Third — below user instruction and `chief-of-staff`, alongside the domain engineering skills. On
contract questions this skill wins over any implementing agent; on implementation questions the
implementing agent wins.
