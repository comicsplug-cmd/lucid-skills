---
id: evolution
component: evolution
domain: architecture
summary: Strangle the old path instead of rewriting it, and test the property you care about.
load_when: A system must absorb a requirement it was not shaped for, without a rewrite — "we need to add this without a rewrite".
bends_when: the old path has no traffic to measure — the strangler has no proof and the cutover is a guess
sources: [fowler-strangler, aws-wa]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A rewrite puts all the risk at the cutover.** The new path earns no trust until the moment it replaces everything. → Route a slice of traffic beside the old path and let it prove itself incrementally.

**Reversibility decides how much analysis a choice deserves.** A library can be swapped after a mistake; a public contract or data model cannot. → Classify decisions by reversibility and spend the analysis on the irreversible ones.

**An architectural property nobody tests is a wish.** Dependency direction or a latency budget stated in a document decays on the first deadline. → Write a fitness function that fails the build when the property is violated.

**A dual path with no end date becomes two systems.** The migration finishes when the old code is deleted, not when traffic reaches 100 percent. → Time-box the migration, name the end state and keep a kill switch until deletion.

**Schema and code in one step cannot be rolled back independently.** A deploy that writes a new shape leaves the old artifact unable to read it. → Expand the schema, backfill, switch reads, then contract in separate steps.

## What good looks like

The next requirement lands on the architecture without a rewrite, and you know which decisions are
reversible before you have to make them.

## How to

1. Strangle rather than rewrite. Put the new path beside the old, route a slice of traffic to it, and
   retire the old when the slice is everything. The old system keeps serving while the new one earns trust.
2. Classify decisions by reversibility first. A reversible choice — a library, an internal interface, a
   queue — can be made fast and cheap. An irreversible one — the data model, a public contract, a vendor
   commitment — earns the analysis.
3. Write a fitness function for each property you actually care about: dependency direction, latency
   budget, module count, no calls from `domain` to `infra`. An architectural property nothing tests is a
   wish, and it decays on the first deadline.
4. Time-box the migration and name its end state. A dual path with no end date becomes permanent, and then
   you are maintaining both architectures.
5. Migrate data in the same order as code: expand, backfill, switch reads, contract. A schema change and a
   code change in one step cannot be rolled back independently.
6. Keep a kill switch for the new path until the old one is deleted. The ability to route back is what
   makes the first slice safe to try.

## Worked example

| Week | Slice | Old path | New path | Gate |
|---|---|---|---|---|
| 1 | internal only | 100% | 0% | tests pass |
| 2 | 1% of traffic | 99% | 1% | error rate flat |
| 4 | 25% | 75% | 25% | p99 within budget |
| 6 | 100% | 0% | 100% | two weeks clean |
| 8 | deleted | — | 100% | code removed |

Week 8 is the one that gets skipped. A strangler that never deletes the old path is two systems and a
comment.

## Variations

- **Branch by abstraction** when the change is internal: introduce the interface, implement both sides,
  flip the implementation, remove the old one — same shape without traffic routing.
- **Expand-contract at the data layer** when the hard part is the schema rather than the code.
- **Fitness function in CI** rather than a review checklist, so the property is enforced on every commit
  instead of remembered at design time.

## Where this bends

Assumes the old path still has traffic. Without it the strangler has no proof of equivalence and the cutover is a guess. `fowler-strangler`

## Signals you got it wrong

- A rewrite in progress for longer than the system it replaces took to build.
- Two systems doing the same job, years after the migration "finished".
- An architectural rule enforced by review comments and violated by the fourth reviewer.
- A migration plan with no end state, so nobody can say when it is done.
