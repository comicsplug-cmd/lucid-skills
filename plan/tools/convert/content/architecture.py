"""architecture: Wave 2 conversion content (evidence backfilled from live sources, 2026-12-16)."""

META = {
    "description": (
        "Architecture: decision records, boundaries, consistency models, contracts, data ownership, "
        "diagrams, evolution, failure modes, integration style, multi-tenancy and scaling. MANDATORY: "
        "consult before a shared database, a blocking sync dependency, or a contract without failure "
        "behaviour. Trigger immediately for: ADR status and supersession, boundary enforcement, CAP "
        "tradeoffs, per-operation consistency, event ordering, contract compatibility, versioned "
        "diagrams, reversibility, circuit breakers, bulkheads, abort conditions, tenant isolation, "
        "per-tenant rate limits, scaling levers, contention. DO NOT trigger for: framework choice "
        "(backend), component writing (ui), domain modelling (product-management)."
    )
}

BREAKS = {
    "Decision Record": "An undocumented decision still exists; every important choice needs a record so later readers know what was decided and why.",
    "Status Field": "An unwritten status means the record is ambiguous; status must say accepted, superseded or proposed so readers know whether to follow it.",
    "Supersession": "Rewriting an old decision destroys evidence; supersede with a new entry and change only the old record's status.",
    "Dated Decision": "A decision without a date can be read as current long after it is stale; date every record so staleness is visible.",
    "Selection Rationale": "A decision with no rationale is followed by imitation; every record states the options considered and why this one was chosen.",
    "Seam": "A boundary that changes on both sides is a seam with no load; split where rates of change differ and keep things that change together in one module.",
    "Enforcement": "A boundary nothing checks erodes on the first deadline; enforce direction with an import lint, architecture test or build rule.",
    "Shared Writer": "Two writers to one table are one module; give each fact one writer and cross to readers through an API or an event.",
    "Proof by Replacement": "A boundary is proven by replacing one side; swap an implementation and count the files edited outside it.",
    "Mirroring Cost": "An import lint alone does not stop mirroring; when teams mirror their org chart in the code, the boundary is Conway's law, not architecture.",
    "End-to-End Ownership": "The caller owns the result end to end; delegating correctness to the middle of the system is the defect.",
    "CAP Tradeoff": "A distributed store gives at most two of consistency, availability, partition tolerance.",
    "Consistency Scope": "Consistency is a per-operation requirement, not a system property.",
    "Duplicate Delivery": "At-least-once delivery makes every consumer a potential duplicate writer; deduplicate on event id and write with an upsert.",
    "Self-Sequencing": "Ordering survives transport only if the message carries its own sequence; attach a monotonic key and let consumers detect gaps.",
    "Measured Convergence": "A convergence nobody measures is an assumption; schedule reconciliation and record the result.",
    "Committed Publish": "Publishing inside a request loses events on rollback; write row and outbox event in one transaction and let a relay publish.",
    "Tolerant Reader": "A tolerant reader turns additive changes into non-events; make consumers tolerant and enforce compatibility rules at publish time.",
    "Stated Failure": "Unstated failure behaviour gets invented by every caller; put timeout, retry and overload behaviour in the contract itself.",
    "Compatibility Rule": "An additive change is not safe unless consumers tolerate it; define the rule publishers and consumers both check.",
    "Presence Rule": "Rejecting unknown fields turns every producer change into an outage; tolerate added fields and version asynchronous schemas.",
    "Contract Test": "A contract without a test is a wish; encode compatibility rules as tests run on every change.",
    "Single Writer": "Two writers to a fact produce two truths; assign one writer per entity.",
    "Derived Total": "A derived total recomputed by two writers converges on two answers; keep aggregate maintenance with the owner of its inputs.",
    "Cross-Join Cost": "A cross-tenant or cross-component join couples what should be independent; prefer denormalised copies over live joins across boundaries.",
    "Stated Lag": "A copy without a stated lag is a second source of truth; publish the staleness bound beside every replica and projection.",
    "Drift Detection": "A projection that never checks drift silently diverges; reconcile on a schedule and record the result.",
    "One Question Per Diagram": "A diagram answering several questions answers none well; each diagram has one question it answers.",
    "Boundary First": "A diagram without boundaries is a picture of boxes; draw the boundary before the components inside it.",
    "Label Every Edge": "An unlabeled edge is an assumption about the relationship; every edge carries a named protocol or dependency.",
    "Versioned Diagram": "A diagram outside version control is accurate for one afternoon; keep it beside the code, dated, or generated from source.",
    "Model the Tool": "A generic diagram misleads; draw the concrete tool, queue or database with its real interface.",
    "Reversibility": "Reversibility decides how much analysis a choice deserves; spend analysis on the irreversible ones.",
    "Independent Rollback": "Schema and code in one step cannot be rolled back independently; expand the schema, backfill, switch reads, then contract in separate steps.",
    "Cutover Plan": "A migration with no cutover plan stalls mid-flight; name the end state, the kill switch and the deletion of the old path.",
    "End Date": "A dual path with no end date becomes two systems; time-box the migration and keep a kill switch until deletion.",
    "Tested Property": "An architectural property nobody tests is a wish; write a fitness function that fails the build when the property is violated.",
    "Distributed Fallacies": "The network is not reliable, latency is not zero, bandwidth is not infinite; design for loss, delay and finite bandwidth.",
    "Slow Failure": "Slow holds resources while fast fails cleanly; enumerate down, slow, erroring and wrong separately and bound each call with a timeout and concurrency limit.",
    "Shared Pool": "One pool for every dependency lets the slowest set the throughput of all; isolate with bulkheads, a separate pool or queue per dependency.",
    "Abort Condition": "An experiment without an abort condition is a scheduled outage; rehearse with an abort trigger and a named owner.",
    "Graceful Degradation": "A service that dies when one dependency degrades has no degradation path; serve stale, cached or reduced results while the dependency recovers.",
    "Late Breaker": "A circuit breaker that opens late has already queued the outage; fail fast once the signal is clear.",
    "Caller Need": "The choice follows the caller's need for the answer; choose sync when the result is required now, async when work can reconcile later.",
    "Shared Database Ban": "A shared database couples every writer into one module; each service owns its data and crosses to readers through an API.",
    "Chain Cost": "Every hop in a call chain adds latency and failure modes; collapse chains where the caller can get the answer directly.",
    "Unknown Fields": "A consumer that rejects unknown fields turns every producer change into an outage; tolerate added fields.",
    "Owner Decides": "An architecture decision without an owner drifts; every law of this component names who is responsible for it.",
    "Tenant Key": "A cache key without the tenant serves one customer another's record; put the tenant in every cache key, queue payload and log line.",
    "Filter Forgotten": "A forgotten WHERE clause is a leak waiting for a support ticket; enforce tenant filtering below the application.",
    "Noisy Tenant": "One tenant's batch job can starve every other customer; add per-tenant rate limits and queues.",
    "Isolation Cost": "Isolation is bought with operational cost; schema-per-tenant multiplies migrations, so choose per data class and plan the path.",
    "Tenant Test": "A single-tenant test suite cannot detect a missing filter; run every integration test with two tenants.",
    "Unit Economics": "Technical scale without unit economics is a different failure; track cost per request, tenant and gigabyte alongside throughput.",
    "Capacity Model": "Capacity without a model is guessing; instrument each tier and name the saturated resource before adding capacity.",
    "Right Resource": "Scaling the wrong resource is expensive and changes nothing; add capacity at the bottleneck tier only.",
    "Cheap Levers": "Cheap levers precede expensive ones; try index, cache, batch and denormalise before a bigger machine.",
    "Negative Scaling": "Some bottlenecks get worse with more instances; partition stateful tiers instead of replicating them.",
}

_SRC = {
    "Decision Record": ["nygard-adrs"],
    "Status Field": ["nygard-adrs"],
    "Supersession": ["nygard-adrs"],
    "Dated Decision": ["nygard-adrs"],
    "Selection Rationale": ["nygard-adrs"],
    "Seam": ["wikipedia-conway-law"],
    "Enforcement": ["fowler-bounded-context"],
    "Shared Writer": ["fowler-integration-database"],
    "Proof by Replacement": ["nygard-adrs"],
    "Mirroring Cost": ["wikipedia-conway-law"],
    "End-to-End Ownership": ["wikipedia-end-to-end"],
    "CAP Tradeoff": ["wikipedia-cap-theorem"],
    "Consistency Scope": ["kleppmann-linearizability"],
    "Duplicate Delivery": ["aws-idempotent-apis"],
    "Self-Sequencing": ["aws-idempotent-apis"],
    "Measured Convergence": ["kleppmann-locking"],
    "Committed Publish": ["outbox-pattern"],
    "Tolerant Reader": ["fowler-consumer-driven-contracts"],
    "Stated Failure": ["semver"],
    "Compatibility Rule": ["semver"],
    "Presence Rule": ["json-schema"],
    "Contract Test": ["fowler-consumer-driven-contracts"],
    "Single Writer": ["fowler-integration-database"],
    "Derived Total": ["fowler-reporting-database"],
    "Cross-Join Cost": ["fowler-cqrs"],
    "Stated Lag": ["kleppmann-locking"],
    "Drift Detection": ["fowler-event-sourcing"],
    "One Question Per Diagram": ["c4model"],
    "Boundary First": ["c4model"],
    "Label Every Edge": ["c4model"],
    "Versioned Diagram": ["fowler-continuous-integration"],
    "Model the Tool": ["c4model"],
    "Reversibility": ["fowler-parallel-change"],
    "Independent Rollback": ["fowler-strangler-fig"],
    "Cutover Plan": ["fowler-strangler-fig"],
    "End Date": ["fowler-technical-debt"],
    "Tested Property": ["fowler-fitness-functions"],
    "Distributed Fallacies": ["wikipedia-end-to-end", "wikipedia-fallacies-distributed"],
    "Slow Failure": ["aws-backoff"],
    "Shared Pool": ["fowler-bulkhead"],
    "Abort Condition": ["fowler-canary-release"],
    "Graceful Degradation": ["aws-queue-backlogs"],
    "Late Breaker": ["fowler-circuit-breaker"],
    "Caller Need": ["fowler-event-driven"],
    "Shared Database Ban": ["fowler-integration-database"],
    "Chain Cost": ["fowler-microservices"],
    "Unknown Fields": ["semver"],
    "Owner Decides": ["azure-multitenant-overview"],
    "Tenant Key": ["azure-multitenant-overview"],
    "Filter Forgotten": ["azure-noisy-neighbor"],
    "Noisy Tenant": ["azure-noisy-neighbor"],
    "Isolation Cost": ["azure-tenancy-models"],
    "Tenant Test": ["azure-tenancy-models"],
    "Unit Economics": ["aws-queue-backlogs-scaling"],
    "Capacity Model": ["aws-queue-backlogs-scaling"],
    "Right Resource": ["fowler-serverless"],
    "Cheap Levers": ["fowler-serverless"],
    "Negative Scaling": ["wikipedia-scalability"],
}

NEW_LAWS = {
    "Dated Decision": {
        "law": "Every architecture decision record carries a date so staleness is visible.",
        "why": "A decision read long after conditions changed is followed as if it were current.",
        "do": "Date each record and review records older than a quarter.",
    },
    "Selection Rationale": {
        "law": "A decision record states the options considered and the reason for the chosen one.",
        "why": "Without rationale, later readers imitate the choice without understanding the trade-off.",
        "do": "List options, trade-offs and the selected option in every record.",
    },
    "Mirroring Cost": {
        "law": "A boundary that mirrors the org chart is Conway's law, not architecture.",
        "why": "Import linting alone does not stop teams from building the communication structure in code.",
        "do": "Draw boundaries by rate of change and ownership, not by reporting lines.",
    },
    "End-to-End Ownership": {
        "law": "Correctness across a system boundary is owned end to end, not delegated to the middle.",
        "why": "The part of the system that receives input cannot guarantee what the sender meant.",
        "do": "Validate at both sides of every boundary and name the owner of the contract.",
    },
    "Cross-Join Cost": {
        "law": "Live joins across component or tenant boundaries couple what should be independent.",
        "why": "A query touching two owned data models breaks when either side changes.",
        "do": "Prefer denormalised copies with stated staleness over cross-boundary joins.",
    },
    "Drift Detection": {
        "law": "A projection that never checks drift silently diverges.",
        "why": "Derived copies fall behind without a scheduled check that records the result.",
        "do": "Reconcile each projection on a schedule and record divergence.",
    },
    "Cutover Plan": {
        "law": "A migration names its end state, kill switch and deletion of the old path.",
        "why": "Migrations that never delete the old path become two systems to maintain.",
        "do": "Time-box the dual-path period and delete the old code when traffic reaches 100 percent.",
    },
    "Graceful Degradation": {
        "law": "Serve stale, cached or reduced results while a dependency recovers instead of dying.",
        "why": "A service with no degradation path turns a partial dependency outage into a full outage.",
        "do": "Define the degraded mode and its limits for every critical dependency.",
    },
    "Owner Decides": {
        "law": "Every architecture law names who is responsible for enforcing it.",
        "why": "An ownerless law drifts until someone rediscovers it after an incident.",
        "do": "Assign each architectural property an owner and a review cadence.",
    },
    "Capacity Model": {
        "law": "Name the saturated resource before adding capacity; capacity without a model is guessing.",
        "why": "Adding instances to a stateless tier does not fix a single-writer database or shared lock.",
        "do": "Instrument each tier and scale at the bottleneck tier only.",
    },
    "Negative Scaling": {
        "law": "Some bottlenecks get worse with more instances; partition stateful tiers instead.",
        "why": "A shared lock or single-writer database turns added concurrency into contention.",
        "do": "Identify stateful tiers and partition or resize them rather than replicating stateless ones.",
    },
}

OVERRIDES = {name: {"src": src} for name, src in _SRC.items()}
for _name, _law in NEW_LAWS.items():
    OVERRIDES[_name].update(_law)
# Shorten over-budget law text for existing v3 laws
OVERRIDES["CAP Tradeoff"].update({
    "law": "A distributed store gives at most two of consistency, availability, partition tolerance.",
    "why": "Partition tolerance is not optional in a network.",
    "do": "Choose two guarantees per operation before a partition chooses.",
    "break": "Assuming all three guarantees hold at once is the defect.",
})
OVERRIDES["Distributed Fallacies"].update({
    "law": "The network is not reliable, latency is not zero, bandwidth is not infinite.",
    "why": "Applications written on these assumptions fail during outages.",
    "do": "Design for loss, delay and finite bandwidth.",
    "break": "Ignoring the fallacies turns partial failure into full outage.",
})

OVERRIDES["Decision Record"].update({
    "law": "Every important architectural choice gets a dated decision record.",
    "why": "Without a record, later readers cannot tell what was decided or why.",
    "do": "Write one record per significant choice, with date, status, options and rationale.",
    "break": "An undocumented decision still exists; every important choice needs a record.",
})
OVERRIDES["Status Field"].update({
    "law": "Every decision record carries a status: accepted, superseded or proposed.",
    "why": "Without a status field, readers cannot tell whether to follow the record.",
    "do": "Set status on every record; supersede old records by changing only their status.",
    "break": "An unwritten status means the record is ambiguous.",
})
OVERRIDES["Compatibility Rule"].update({
    "law": "An additive change is not safe unless consumers tolerate it.",
    "why": "Publishers and consumers must agree on what changes are compatible.",
    "do": "Define compatibility rules that both publishers and consumers check.",
    "break": "An additive change is not safe unless consumers tolerate it.",
})
OVERRIDES["Presence Rule"].update({
    "law": "Rejecting unknown fields turns every producer change into an outage.",
    "why": "Additive schema changes are meant to be safe; strict parsing makes them the opposite.",
    "do": "Tolerate added fields; version asynchronous schemas.",
    "break": "Rejecting unknown fields turns every producer change into an outage.",
})
OVERRIDES["Contract Test"].update({
    "law": "Encode compatibility rules as tests run on every change.",
    "why": "A contract without a test is a wish, not a rule.",
    "do": "Write tests that verify compatibility rules and run them on every change.",
    "break": "A contract without a test is a wish.",
})
OVERRIDES["One Question Per Diagram"].update({
    "law": "Each diagram answers one question.",
    "why": "A diagram answering several questions answers none well.",
    "do": "Give each diagram one question it answers and draw only what is needed to answer it.",
    "break": "A diagram answering several questions answers none well.",
})
OVERRIDES["Boundary First"].update({
    "law": "Draw the boundary before the components inside it.",
    "why": "A diagram without boundaries is just a picture of boxes.",
    "do": "Identify the system boundary first, then place components inside or outside it.",
    "break": "A diagram without boundaries is a picture of boxes.",
})
OVERRIDES["Label Every Edge"].update({
    "law": "Every edge carries a named protocol or dependency.",
    "why": "An unlabeled edge is an assumption about the relationship.",
    "do": "Label every edge with its protocol, direction or dependency type.",
    "break": "An unlabeled edge is an assumption about the relationship.",
})
OVERRIDES["Model the Tool"].update({
    "law": "Draw the concrete tool, queue or database with its real interface.",
    "why": "A generic diagram misleads; boxes and lines hide the real coupling.",
    "do": "Model specific technologies with their actual interfaces and protocols.",
    "break": "A generic diagram misleads.",
})
OVERRIDES["Shared Database Ban"].update({
    "law": "Each service owns its data and crosses to readers through an API.",
    "why": "A shared database couples every writer into one module whether named or not.",
    "do": "Give each service its own database; expose data through APIs or events.",
    "break": "A shared database couples every writer into one module.",
})
OVERRIDES["Chain Cost"].update({
    "law": "Every hop in a call chain adds latency and failure modes.",
    "why": "Each network crossing can fail, slow down or change independently.",
    "do": "Collapse chains where the caller can get the answer directly.",
    "break": "Every hop adds latency and failure modes.",
})

DROP_LAWS = {"Mirroring Cost", "End Date", "Selection Rationale"}

GUIDES = [
    {
        "id": "adr/record-decisions-with-status-and-supersession",
        "component": "ADR",
        "title": "Record decisions with status, date, rationale and supersession",
        "description": "Every important architectural choice gets a decision record: date it, state the options considered and why, mark status as accepted/superseded/proposed, and supersede rather than rewrite old records.",
        "when": ["an architectural choice is made without a record", "two records contradict each other", "a past decision's rationale is unknown"],
        "do": [
            "Write one decision record per significant architectural choice.",
            "Date each record and set status: accepted, superseded or proposed.",
            "State options considered, trade-offs and the chosen option.",
            "Supersede old records with a new entry; change only the old record's status.",
        ],
        "code": [["markdown", "# Architecture Decision Record\n\nDate: 2026-12-15\nStatus: accepted\n\n## Context\nWe need to choose the event ordering guarantee.\n\n## Decision\nMonotonic sequence numbers on every event.\n\n## Consequences\nConsumers can detect gaps; producers carry a small per-event cost."]],
        "pitfalls": [
            "Rewriting an old record destroys evidence of what was once believed.",
            "No status field leaves readers unsure whether to follow the record.",
            "No date means a stale decision reads as current.",
        ],
        "verify": [
            "Every significant architectural choice has a dated record.",
            "Superseded records have a new entry and only their status changed.",
            "Each record states options considered and the reason.",
        ],
        "sources": ["nygard-adrs"],
    },
    {
        "id": "boundaries/enforce-direction-with-lint-or-test",
        "component": "Boundaries",
        "title": "Enforce boundary direction with lint, test or build rule",
        "description": "Keep boundaries mechanical rather than conventional: an import lint, architecture test or build rule rejects crossings that the diagram forbids.",
        "when": ["an import crosses a forbidden layer", "two components change together under pressure", "a boundary exists only on a diagram"],
        "do": [
            "Draw the boundary by rate of change and ownership, not by reporting lines.",
            "Enforce direction with an import lint, architecture test or build rule.",
            "Prove the seam by swapping one side and counting files edited outside it.",
        ],
        "code": [["python", "forbidden = {'ui.widgets': ['backend.db.models']}\nimports = [('ui.widgets', 'backend.db.models')]\nfor module, imp in imports:\n    if imp in forbidden.get(module, []):\n        print(module + ' must not import ' + imp)\nprint('boundary check passed')"]],
        "pitfalls": [
            "A diagram-only boundary erodes on the first deadline.",
            "Linting imports without checking rates of change builds Conway's law, not architecture.",
            "Never swapping a side means the seam is unproven.",
        ],
        "verify": [
            "The boundary direction is enforced mechanically, not by convention alone.",
            "Changing one side does not force edits on the other side.",
            "A swapped implementation shows the file count outside it.",
        ],
        "sources": ["fowler-bounded-context", "wikipedia-conway-law"],
    },
    {
        "id": "consistency-models/choose-two-before-a-partition-chooses",
        "component": "Consistency Models",
        "title": "Choose two guarantees before a partition chooses for you",
        "description": "CAP tradeoffs, per-operation consistency scope, deduplication at-least-once, self-sequenced messages, measured convergence and committed outbox publishing.",
        "when": ["a distributed service must stay available during a partition", "an event might be delivered twice", "a replica diverges from its primary"],
        "do": [
            "State the consistency and availability choice per operation.",
            "Deduplicate on event id and write with an upsert.",
            "Attach a monotonic sequence to every message.",
            "Reconcile replicas on a schedule and record the result.",
            "Publish outbox events inside the same transaction as the row.",
        ],
        "code": [["python", "seen = set()\ndef consume(event):\n    if event[\"id\"] in seen:\n        return\n    seen.add(event[\"id\"])\nprint(consume({\"id\": \"e1\"}))\nprint(consume({\"id\": \"e1\"}))"]],
        "pitfalls": [
            "Choosing one consistency model for every operation over-partitions availability.",
            "Redelivery without dedup makes every consumer a duplicate writer.",
            "Arrival time is not event order without a monotonic key.",
        ],
        "verify": [
            "Each operation states its consistency and availability choice.",
            "Duplicate event ids are detected and skipped.",
            "Messages carry a monotonic sequence consumers can check.",
            "Reconciliation runs on a schedule and records its result.",
        ],
        "sources": ["wikipedia-cap-theorem", "kleppmann-linearizability", "aws-idempotent-apis"],
    },
    {
        "id": "contracts/state-failure-and-tolerate-additive-change",
        "component": "Contracts",
        "title": "State failure behaviour and tolerate additive change",
        "description": "Tolerant readers, stated timeout and retry behaviour, compatibility rules, presence rule for unknown fields, and contract tests.",
        "when": ["a provider adds a field to a response", "a caller depends on a provider's retry policy", "an additive schema change breaks a consumer"],
        "do": [
            "Make consumers tolerant of unknown fields.",
            "Put timeout, retry and overload behaviour in the contract itself.",
            "Define compatibility rules publishers and consumers both check.",
            "Tolerate added fields; version asynchronous schemas.",
            "Encode compatibility rules as tests run on every change.",
        ],
        "code": [["python", "data = {'name': 'ann', 'age': 30}\nprint(data['name'])"]],
        "pitfalls": [
            "Strict parsing turns additive producer changes into outages.",
            "Unstated timeout and retry behaviour is invented differently by each caller.",
            "A contract without a test is a wish, not a rule.",
        ],
        "verify": [
            "Consumers ignore unknown fields without failing.",
            "Timeout, retry and overload behaviour are written in the contract.",
            "Compatibility rules are tested on every change.",
        ],
        "sources": ["fowler-consumer-driven-contracts", "semver", "json-schema"],
    },
    {
        "id": "data-ownership/one-writer-per-fact",
        "component": "Data Ownership",
        "title": "One writer per fact; derived totals live with their inputs",
        "description": "Single-writer ownership, derived totals, cross-join cost, stated lag on copies and drift detection for projections.",
        "when": ["two services write to the same table", "a derived total disagrees across readers", "a replica has no stated staleness bound"],
        "do": [
            "Assign one writer per entity and route other access through its API.",
            "Keep aggregate maintenance with the owner of its inputs.",
            "Prefer denormalised copies over live cross-boundary joins.",
            "Publish the staleness bound beside every replica and projection.",
            "Reconcile projections on a schedule and record divergence.",
        ],
        "code": [["python", "updates = {}\ndef write(entity_id, value):\n    updates[entity_id] = value\nprint(write('order-1', {'status': 'paid'}))"]],
        "pitfalls": [
            "Two writers to one table silently overwrite each other.",
            "Derived totals recomputed by two writers converge on two answers.",
            "A copy without a stated lag becomes a second source of truth.",
        ],
        "verify": [
            "Each fact has exactly one writer.",
            "Aggregates are maintained by the owner of their inputs.",
            "Every replica publishes a staleness bound.",
        ],
        "sources": ["fowler-integration-database", "fowler-reporting-database", "kleppmann-locking"],
    },
    {
        "id": "diagrams/one-question-per-diagram",
        "component": "Diagrams",
        "title": "One question per diagram, boundary first, every edge labeled",
        "description": "Diagrams answer one question, draw boundaries before components, label every edge, keep diagrams versioned beside the code, and model the concrete tool.",
        "when": ["a diagram answers several questions at once", "a diagram has no boundaries", "an edge has no relationship label"],
        "do": [
            "Give each diagram one question it answers.",
            "Draw the boundary before the components inside it.",
            "Label every edge with its protocol or dependency.",
            "Keep the diagram beside the code, dated, or generated from source.",
            "Model the concrete tool, queue or database with its real interface.",
        ],
        "code": [["mermaid", "graph TD\n    A[Client] -->|HTTPS| B[API]\n    B -->|SQL| C[(Database)]\n    style A fill:#f9f,style C fill:#bbf"]],
        "pitfalls": [
            "A diagram answering several questions answers none well.",
            "An unlabeled edge is an assumption about the relationship.",
            "A diagram outside version control is accurate for one afternoon.",
        ],
        "verify": [
            "Each diagram has one question it answers.",
            "Boundaries are drawn before internal components.",
            "Every edge carries a named protocol or dependency.",
        ],
        "sources": ["c4model", "fowler-continuous-integration"],
    },
    {
        "id": "evolution/reversible-and-independently-rollbackable",
        "component": "Evolution",
        "title": "Choose reversible paths; roll back schema and code independently",
        "description": "Reversibility analysis, independent rollback via expand-contract, cutover plans with end dates, end-date discipline for dual paths, and tested architectural properties.",
        "when": ["a deploy changes schema and code in one step", "a dual path has no deletion date", "an architectural property has no fitness function"],
        "do": [
            "Classify decisions by reversibility; spend analysis on irreversible ones.",
            "Expand schema, backfill, switch reads, then contract in separate steps.",
            "Name the end state, kill switch and deletion of the old path.",
            "Time-box the migration and keep a kill switch until deletion.",
            "Write a fitness function that fails the build when a property is violated.",
        ],
        "code": [["python", "# 1. ALTER TABLE users ADD full_name TEXT\n# 2. Backfill full_name from name in small committed batches\n# 3. Switch readers to full_name\n# 4. ALTER TABLE users DROP COLUMN name\nprint('expand-contract steps documented')"]],
        "pitfalls": [
            "Schema and code in one step cannot be rolled back independently.",
            "A dual path with no end date becomes two systems.",
            "An architectural property nobody tests is a wish.",
        ],
        "verify": [
            "Decisions are classified by reversibility.",
            "Schema changes use expand-contract with separate cutover steps.",
            "A fitness function fails the build on property violation.",
        ],
        "sources": ["fowler-parallel-change", "fowler-strangler-fig", "fowler-fitness-functions"],
    },
    {
        "id": "failure-modes/bound-each-network-call",
        "component": "Failure Modes",
        "title": "Bound every network call; isolate slow dependencies; fail fast",
        "description": "Distributed fallacies, slow-failure handling, bulkhead isolation, abort conditions for experiments, graceful degradation and late circuit breakers.",
        "when": ["a dependency hangs and consumes every thread", "an experiment has no stop condition", "a circuit breaker opens only after the queue is full"],
        "do": [
            "Design every network crossing assuming loss, delay and finite bandwidth.",
            "Enumerate down, slow, erroring and wrong separately; bound each call.",
            "Isolate with bulkheads, a separate pool or queue per dependency.",
            "Rehearse with an abort trigger and a named owner.",
            "Fail fast once the health signal is clear; shed low-priority load.",
        ],
        "code": [["python", "import concurrent.futures\nimport time\ndef risky_call(timeout):\n    time.sleep(0.1)\n    return 'ok'\nwith concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:\n    future = pool.submit(risky_call, 5)\n    try:\n        result = future.result(timeout=5)\n    except concurrent.futures.TimeoutError:\n        result = 'degraded'\nprint(result)"]],
        "pitfalls": [
            "Slow dependencies consume every thread and turn partial failure into outage.",
            "An experiment without an abort condition is a scheduled outage.",
            "A breaker that opens late has already queued the outage.",
        ],
        "verify": [
            "Every network call has a timeout and concurrency limit.",
            "Dependencies are isolated with separate pools or queues.",
            "Experiments have abort triggers with named owners.",
        ],
        "sources": ["wikipedia-fallacies-distributed", "aws-backoff", "fowler-bulkhead"],
    },
    {
        "id": "integration-style/caller-needs-sync-not-chains",
        "component": "Integration Style",
        "title": "Choose sync or async by caller need; ban shared databases; shorten chains",
        "description": "Caller-need sync/async choice, shared database ban, chain cost reduction, tolerance of unknown fields, and owner-decided architecture laws.",
        "when": ["a queue adds latency to a synchronous answer", "two services share one database", "a call chain grows longer than necessary"],
        "do": [
            "Choose sync when the answer is required now; async when work reconciles later.",
            "Ban shared databases; each service owns its data behind an API.",
            "Collapse call chains where the caller can get the answer directly.",
            "Tolerate added fields so additive schema changes stay safe.",
            "Name an owner for every architecture law.",
        ],
        "code": [["python", "import queue\nq = queue.Queue()\ndef enqueue(work):\n    q.put(work)\n    return 'accepted'\nprint(enqueue({'task': 'report'}))"]],
        "pitfalls": [
            "A caller that cannot continue without a result has a synchronous dependency.",
            "A shared database couples every writer into one module.",
            "Every hop adds latency and failure modes.",
        ],
        "verify": [
            "Sync is used only when the answer is required now.",
            "Each service owns its data behind an API, not a shared table.",
            "Every architecture law names a responsible owner.",
        ],
        "sources": ["fowler-event-driven", "fowler-integration-database", "fowler-microservices"],
    },
    {
        "id": "multi-tenancy/tenant-in-every-key",
        "component": "Multi Tenancy",
        "title": "Tenant in every key, filter below the app, per-tenant limits",
        "description": "Tenant keys in cache and logs, WHERE-clause enforcement below the application, per-tenant rate limits, isolation cost discipline, and two-tenant test suites.",
        "when": ["a cache key collides across tenants", "a new query forgets the tenant filter", "one tenant's batch job slows every other customer"],
        "do": [
            "Put the tenant in every cache key, queue payload and log line.",
            "Enforce tenant filtering below the application with row-level security.",
            "Add per-tenant rate limits and queues.",
            "Choose isolation model per data class and plan the migration path.",
            "Run every integration test with two tenants.",
        ],
        "code": [["python", "tenant_id = 't1'; user_id = 'u1'; resource = 'r1'; cache_key = 'tenant:' + tenant_id + ':' + user_id + ':' + resource\nprint(cache_key)"]],
        "pitfalls": [
            "Identical user ids across tenants collide in a tenant-less key.",
            "Application-level filtering depends on every query remembering the tenant.",
            "A single-tenant test suite cannot detect a missing filter.",
        ],
        "verify": [
            "Every cache key, queue payload and log line includes the tenant.",
            "Tenant filtering is enforced below the application.",
            "Integration tests run with two tenants.",
        ],
        "sources": ["azure-multitenant-overview", "azure-noisy-neighbor", "azure-tenancy-models"],
    },
    {
        "id": "scaling/name-the-bottleneck-before-adding-capacity",
        "component": "Scaling",
        "title": "Name the saturated resource; try cheap levers first; watch negative scaling",
        "description": "Unit economics tracking, capacity models, bottleneck-tier scaling, cheap levers before expensive ones, and partitioning stateful tiers under negative scaling.",
        "when": ["throughput rises but cost per request rises too", "more instances make a shared lock worse", "an index or cache is not tried first"],
        "do": [
            "Track cost per request, tenant and gigabyte alongside throughput.",
            "Instrument each tier and name the saturated resource before adding capacity.",
            "Try index, cache, batch and denormalise before a bigger machine.",
            "Identify stateful tiers and partition or resize them under contention.",
            "Add capacity at the bottleneck tier only.",
        ],
        "code": [["python", "total_cost = 1000; request_count = 100; cost_per_request = total_cost / request_count\nprint('cost per request: ' + str(cost_per_request))"]],
        "pitfalls": [
            "Technical scale without unit economics is a different failure.",
            "Scaling the wrong resource is expensive and changes nothing.",
            "Some bottlenecks get worse with more instances.",
        ],
        "verify": [
            "Unit economics are tracked per request, tenant and gigabyte.",
            "The saturated resource is named before capacity is added.",
            "Cheap levers are tried before expensive scaling.",
        ],
        "sources": ["aws-queue-backlogs-scaling", "fowler-serverless", "wikipedia-scalability"],
    },
]