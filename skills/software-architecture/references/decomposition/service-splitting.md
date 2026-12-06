# Service Splitting and Decomposition

## The only honest reason to split

Split when **two parts of the system must change at different rates, for different reasons, owned by
different people** — and the coordination cost of keeping them together exceeds the operational cost of
separating them.

Not reasons to split:

| Stated reason | What it usually is |
|---|---|
| "Microservices are best practice" | Fashion with an operational bill |
| "It will scale better" | Usually a query, cache, or index problem |
| "The code is messy" | A module boundary problem, not a deployment one |
| "Different teams own it" | True only if the teams are real and independent |
| "We want to use different languages" | A cost, rarely a benefit |

## Monolith first

A modular monolith is the correct default until a measured constraint forces otherwise. Modules inside
one process give you boundaries without network calls, distributed transactions, or partial failure.

| Stage | Shape | Exit condition |
|---|---|---|
| 1 | Single deployable, clear modules, one database schema per module | A module needs independent scaling or release |
| 2 | Single deployable, extracted module with its own schema | A module needs an independent failure domain |
| 3 | Services per bounded context | Org scale or regulatory isolation requires it |

Skipping stage 1 is the expensive mistake: you get the distributed version of a tangle, and now the
tangle is over the network.

## Decomposition drivers

| Driver | Question | Signal |
|---|---|---|
| Change rate | Do these parts change together? | Same commit, same reviewer, every time |
| Scaling | Does one part need 10× the capacity of the rest? | Measured CPU, memory, or connection pressure |
| Failure isolation | Must this part survive that part's outage? | A stated availability target per capability |
| Ownership | Do different teams block each other? | Queue time, not code quality |
| Compliance | Must this data stay in a jurisdiction? | Legal requirement, not preference |
| Technology | Is there a genuine platform constraint? | A library that cannot run in the current runtime |

Pick at most two drivers. A split justified by five reasons is a split nobody measured.

## Where to cut

Cut along **bounded contexts**: a capability with its own vocabulary, its own rules, and its own data.

| Good cut | Bad cut |
|---|---|
| Orders vs billing | `utils` vs `helpers` |
| Identity vs profile | Read path vs write path in one aggregate |
| Ingest vs reporting | Every entity in the domain model |

The test: can you describe the module's job in one sentence without "and"?

## Distributed monolith smells

The failure mode of a premature split. Any three of these means the boundary is in the wrong place.

- Services deployed together, always.
- A change requires coordinated releases across three services.
- One service reads another's database.
- Synchronous call chains four deep for a single page.
- Shared library that encodes the domain model for everyone.
- Every request fans out and one slow service degrades all.

## Data ownership

A service that does not own its data is not a service; it is a client with a deployment pipeline.

| Rule | Consequence if broken |
|---|---|
| One writer per table | Silent divergence, unclear source of truth |
| Cross-service reads go through the contract | Coupling to internal schema |
| Shared database = shared failure and shared schema changes | You have a monolith with extra steps |
| Reporting reads replicas or events, not primary tables | Reporting load starves the product |

## Extraction sequence

1. **Identify the seam** by change history, not by diagram.
2. **Make the module explicit** inside the monolith: own schema, own interface, no reach-across.
3. **Put a contract** on the interface and test it.
4. **Extract the process** behind the same contract; callers do not change.
5. **Move the data** with expand → migrate → contract (see `references/migration/expand-migrate-contract.md`).
6. **Remove the old path** and delete the code. A split that leaves the old path alive is two systems.

## What to write down

For each proposed split: the driver, the measured signal, the contract, the owner, the rollback, and
what would cause the boundary to move back. If the last item cannot be answered, the split is a
one-way door and needs an ADR.
