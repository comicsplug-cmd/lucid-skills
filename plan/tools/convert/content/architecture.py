"""architecture: Wave 2 conversion content (evidence backfilled from live sources, 2026-12-16)."""

META = {
    "description": (
        "System shape: module and service boundaries, contracts, data ownership, integration "
        "style, consistency models, scaling, multi-tenancy, failure modes, evolution, ADRs and "
        "diagrams. MANDATORY: consult before deciding where a boundary goes, how services talk, "
        "who owns data, or how a system changes safely. Trigger immediately for: bounded "
        "contexts and shared databases, ADRs and supersession, consumer-driven contracts and "
        "tolerant readers, consistency levels and idempotent consumers, reporting copies and "
        "drift, C4 diagrams, parallel change and strangler migration, fitness functions, "
        "bulkheads and circuit breakers, tenant isolation and noisy neighbours, capacity and "
        "queue backlogs. "
        "DO NOT trigger for: code-level patterns (programming), deployment mechanics (devops), "
        "API wire details (backend), query and schema tuning (database)."
    )
}

BREAKS = {
    # ADR
    "Decision Record": "A trivial, fully reversible choice may stay unwritten; a decision with no record is the defect.",
    "Status Field": "A record drafted once for discussion may start unlabelled; a record whose status nobody can read is the defect.",
    "Supersession": "A typo or clarification that changes nothing may be edited; reversing a decision by editing the old record is the defect.",
    "Dated Decision": "A decision made this week may carry only a year; an undated decision whose era is unknowable is the defect.",
    "Selection Rationale": "An obvious, forced choice may state only the outcome; a choice with no rationale to re-evaluate is the defect.",
    # Boundaries
    "Seam": "A seam that carries real, independent change is a boundary; drawing one over code that always changes together is the defect.",
    "Enforcement": "A prototype may leave the boundary unguarded; a boundary with nothing checking it is the defect.",
    "Shared Writer": "A genuinely shared, owned library module may write to its own store; two services writing one table is the defect.",
    "Proof by Replacement": "A tiny, stable helper may never need replacing; an untested boundary assumed to be real is the defect.",
    "Mirroring Cost": "A derived copy whose lag and rebuild cost are accepted may exist; mirroring without measuring that cost is the defect.",
    "End-to-End Ownership": "A shared platform service may own one capability end to end; ownership split so no one can change a flow alone is the defect.",
    # Consistency Models
    "CAP Tradeoff": "A single-node system may claim strong properties trivially; claiming all three in a distributed system is the defect.",
    "Consistency Scope": "A read-only reporting path may be weak everywhere; strong consistency demanded everywhere is the defect.",
    "Duplicate Delivery": "A handler that is naturally idempotent may skip dedupe; assuming exactly-once from the broker is the defect.",
    "Self-Sequencing": "A single-partition log may order for you; ordering expected from transport alone is the defect.",
    "Measured Convergence": "A copy refreshed synchronously needs no convergence metric; convergence assumed is the defect.",
    "Committed Publish": "A relay reading the committed log may publish afterwards; publishing inside the request transaction is the defect.",
    # Contracts
    "Tolerant Reader": "A consumer of a frozen, versioned contract may be strict; breaking on additive changes is the defect.",
    "Stated Failure": "A failure mode truly impossible in the domain may be omitted; failure behaviour left for callers to invent is the defect.",
    "Compatibility Rule": "A private contract with one coordinated consumer may break in lockstep; silent breaking changes are the defect.",
    "Presence Rule": "An explicitly optional field may be absent; readers assuming every field exists are the defect.",
    "Contract Test": "A contract with one in-repo consumer may be tested together; cross-team contracts without contract tests are the defect.",
    # Data Ownership
    "Single Writer": "A single-owner derived view may be read by many; two writers to one fact are the defect.",
    "Derived Total": "A total derived once from the owning write side is fine; each reader computing its own is the defect.",
    "Cross-Join Cost": "A small, bounded join may stay in one database; a join made into several network calls is the defect.",
    "Stated Lag": "A synchronous copy has no lag to state; a copy presented as current with no stated lag is the defect.",
    "Drift Detection": "A fully rebuilt-nightly copy may check itself automatically; drift nobody detects is the defect.",
    # Diagrams
    "One Question Per Diagram": "A simple system may fit one page; a diagram answering five questions at once is the defect.",
    "Boundary First": "A sketch of one function may start inside; system diagrams starting at classes are the defect.",
    "Label Every Edge": "An obvious request-response arrow may stay plain; edges whose protocol or direction is unstated are the defect.",
    "Versioned Diagram": "A throwaway whiteboard photo may expire; the system's only diagram living outside version control is the defect.",
    "Model the Tool": "A quick hand sketch for one conversation is fine; a model no tool can check or regenerate is the defect.",
    # Evolution
    "Reversibility": "An irreversible choice deserves the deep analysis it gets; analysing a reversible one to death is the defect.",
    "Independent Rollback": "A stateless code change may roll back alone; schema and code forced into one step is the defect.",
    "Cutover Plan": "A tiny system may switch in one step; a migration with no staged cutover is the defect.",
    "End Date": "A dual path with a dated retirement is a migration; a dual path with no end date is the defect.",
    "Tested Property": "A property with no test may be accepted as a wish; an architectural property never tested is the defect.",
    # Failure Modes
    "Distributed Fallacies": "An in-process call may ignore them; designing as if the network were reliable is the defect.",
    "Slow Failure": "A batch job with its own outer deadline may wait; unbounded waits in a request path are the defect.",
    "Shared Pool": "A single, uniform dependency may share a pool; the slowest dependency setting everyone's throughput is the defect.",
    "Abort Condition": "A tiny reversible config change may not need one; an experiment with no abort condition is the defect.",
    "Graceful Degradation": "A system with no overload path yet may simply fail fast; shedding everything or nothing by default is the defect.",
    "Late Breaker": "A breaker tuned by measurement may open when it should; one that opens after the queue forms is the defect.",
    # Integration Style
    "Caller Need": "A fire-and-forget event may be right when no answer is needed; forcing request-response everywhere is the defect.",
    "Shared Database Ban": "A single application may use its own database; another service writing to it directly is the defect.",
    "Chain Cost": "A co-located call may be cheap; a long synchronous chain treated as one call is the defect.",
    "Unknown Fields": "A contract that forbids additions explicitly may reject them; consumers breaking on unknown fields is the defect.",
    "Owner Decides": "A consumer-driven contract may shape the API; the consumer dictating the owner's model is the defect.",
    # Multi Tenancy
    "Tenant Key": "A single-tenant deployment may omit the key; shared keys without tenant is the defect.",
    "Filter Forgotten": "A global admin view may be unfiltered by design; tenant data reachable by one forgotten WHERE is the defect.",
    "Noisy Tenant": "A tiny, known tenant base may share freely; one tenant able to starve the rest is the defect.",
    "Isolation Cost": "A low-risk internal tool may share everything; isolation bought without measuring its cost is the defect.",
    "Tenant Test": "A single-tenant test suite may cover the rest; shipping tenant features without multi-tenant tests is the defect.",
    # Scaling
    "Unit Economics": "A funded research system may ignore cost; scaling that ignores unit cost is the defect.",
    "Capacity Model": "A tiny internal tool may run on one guess; capacity asserted without a model is the defect.",
    "Right Resource": "A system proven CPU-bound may scale compute; scaling instances against a non-compute limit is the defect.",
    "Cheap Levers": "A measured hot spot may go straight to the expensive fix; expensive levers tried first are the defect.",
    "Negative Scaling": "A single-worker queue may scale by adding workers; adding instances against a shared bottleneck is the defect.",
}

NEW_LAWS = {
    "Decision Record": {
        "law": "A significant decision is written down where the next person can find it.",
        "why": "The people who made the choice leave, and without a record the next team re-litigates it with worse information.",
        "do": "Record the context, the decision and its consequences in the repository.",
    },
    "Status Field": {
        "law": "A decision record carries its status: proposed, accepted, deprecated or superseded.",
        "why": "Without a status, a reader cannot tell an accepted decision from a rejected idea and may implement the wrong one.",
        "do": "Mark each record with its status and update it when the decision changes.",
    },
    "Dated Decision": {
        "law": "A decision is dated so its era is visible.",
        "why": "A choice that was right under last year's traffic or team size may be wrong now, and only the date tells the reader which era it belongs to.",
        "do": "Put the date on every decision record and review old ones in that light.",
    },
    "Selection Rationale": {
        "law": "The record states why this option was chosen over the alternatives.",
        "why": "The outcome alone gives a later reader nothing to re-evaluate when the constraints change, so the choice gets copied blindly.",
        "do": "List the alternatives considered and the reason this one won.",
    },
    "Mirroring Cost": {
        "law": "A mirrored copy costs lag, rebuild time and a second thing to keep correct.",
        "why": "A copy made to avoid a join or a call quietly becomes a second system whose divergence nobody budgeted for.",
        "do": "Measure the copy's lag and rebuild cost before choosing it over a direct read.",
    },
    "End-to-End Ownership": {
        "law": "Each capability has one owner from its interface to its data.",
        "why": "When the interface, the logic and the storage belong to different teams, every change needs a meeting and no one can be responsible for the result.",
        "do": "Assign the whole flow, including its data, to one owning team.",
    },
    "Compatibility Rule": {
        "law": "A published contract changes only in compatible ways until a new major version.",
        "why": "Consumers are built against the old contract, so removing or renaming a field breaks them without any deploy of their own.",
        "do": "Add rather than remove, and reserve breaking changes for a versioned contract with a migration window.",
    },
    "Presence Rule": {
        "law": "A field's presence is part of the contract, declared explicitly.",
        "why": "A reader that assumes a field always exists crashes on its first absence, and a writer that drops it silently creates that absence.",
        "do": "Declare which fields are required and which are optional and read accordingly.",
    },
    "Contract Test": {
        "law": "A contract between independent teams is checked by tests on both sides.",
        "why": "Each side's assumption about the other's behaviour is otherwise discovered in production, where the fix costs an incident.",
        "do": "Run consumer-driven contract tests in both pipelines before release.",
    },
    "Cross-Join Cost": {
        "law": "A join that must cross services is paid for in latency and availability, not just in code.",
        "why": "A join the database used to do becomes several network calls plus partial-failure handling, and the easy-looking query now has a tail and a failure mode.",
        "do": "Move the data, duplicate deliberately, or accept the join's latency and failure cost explicitly.",
    },
    "Drift Detection": {
        "law": "A derived copy needs a check that proves it still matches its source.",
        "why": "Copies drift silently through missed events and schema changes, and the first person to notice is usually a customer.",
        "do": "Reconcile the copy against the source on a schedule and alert on divergence.",
    },
    "One Question Per Diagram": {
        "law": "A diagram answers one question at one level of abstraction.",
        "why": "A picture that tries to show deployment, data flow and class structure at once answers none of them and gets ignored.",
        "do": "Choose the question, then draw only what answers it.",
    },
    "Boundary First": {
        "law": "A system diagram starts with the system's boundary and what lies outside it.",
        "why": "Starting at classes hides the decisions that actually fail: who calls in, what is called, and which data crosses which boundary.",
        "do": "Draw the system, its users and its external dependencies before any internals.",
    },
    "Label Every Edge": {
        "law": "Every edge names its direction and its protocol or meaning.",
        "why": "An unlabelled arrow can be read as a call, an event or a dependency in either direction, and readers implement the wrong one.",
        "do": "Label each arrow with who initiates it and what travels across it.",
    },
    "Model the Tool": {
        "law": "A living architecture model is expressed so a tool can check and regenerate it.",
        "why": "A diagram drawn once in a graphics tool cannot be reviewed, diffed or tested, so it quietly stops matching the system.",
        "do": "Keep the model as code or structured text and generate the diagrams from it.",
    },
    "Cutover Plan": {
        "law": "A migration moves traffic in stages, with each stage reversible.",
        "why": "A single big-bang cutover makes every small mistake a full outage, while staged moves let each one be measured and undone.",
        "do": "Route a small slice first, measure, then expand or roll back before continuing.",
    },
    "Graceful Degradation": {
        "law": "Overload is answered by shedding less-important work, not by serving everything slower.",
        "why": "Trying to serve every request under overload turns a partial slowdown into a total outage, while shedding keeps the critical path alive.",
        "do": "Decide in advance which work is shed first when capacity runs out.",
    },
    "Shared Database Ban": {
        "law": "A service's data is touched only through that service, never by another's SQL.",
        "why": "A second writer to the same tables couples every schema change to every consumer, so the boundary dissolves without anyone voting for it.",
        "do": "Expose the data through the owner's interface and migrate the direct readers.",
    },
    "Chain Cost": {
        "law": "A synchronous chain costs the sum of its links' latency and its weakest link's availability.",
        "why": "Five sequential calls at 40ms each and 99.9% uptime each become a slow, fragile 'single' request, even though every service looks healthy alone.",
        "do": "Count the chain's latency and availability before adding another synchronous hop.",
    },
    "Owner Decides": {
        "law": "The owner of the data decides its model; consumers negotiate the contract, not the internals.",
        "why": "A consumer that dictates the owner's schema turns its convenience into the owner's constraint, and the next consumer gets a veto too.",
        "do": "Let the owner shape the model and agree the exposed contract together.",
    },
    "Capacity Model": {
        "law": "Capacity is computed from measured rate, latency and headroom, not from hope.",
        "why": "A system sized by intuition looks fine until the week it is not, and the first measurement happens during the incident.",
        "do": "Model in-flight work from arrival rate and time in system, then keep headroom above it.",
    },
}

_SRC = {
    "Decision Record": ["nygard-adrs"],
    "Status Field": ["nygard-adrs"],
    "Supersession": ["nygard-adrs"],
    "Dated Decision": ["nygard-adrs"],
    "Selection Rationale": ["adr-home"],
    "Seam": ["fowler-bounded-context"],
    "Enforcement": ["fowler-bounded-context"],
    "Shared Writer": ["fowler-integration-database"],
    "Proof by Replacement": ["fowler-bounded-context"],
    "Mirroring Cost": ["fowler-reporting-database"],
    "End-to-End Ownership": ["wikipedia-end-to-end", "fowler-bounded-context"],
    "CAP Tradeoff": ["wikipedia-cap-theorem"],
    "Consistency Scope": ["wikipedia-linearizability"],
    "Duplicate Delivery": ["aws-idempotent-apis"],
    "Self-Sequencing": ["kleppmann-locking"],
    "Measured Convergence": ["wikipedia-eventual-consistency"],
    "Committed Publish": ["outbox-pattern"],
    "Tolerant Reader": ["fowler-consumer-driven-contracts"],
    "Stated Failure": ["fowler-consumer-driven-contracts"],
    "Compatibility Rule": ["semver"],
    "Presence Rule": ["json-schema-object"],
    "Contract Test": ["fowler-consumer-driven-contracts"],
    "Single Writer": ["fowler-event-sourcing"],
    "Derived Total": ["fowler-cqrs"],
    "Cross-Join Cost": ["fowler-microservices"],
    "Stated Lag": ["fowler-reporting-database"],
    "Drift Detection": ["fowler-reporting-database", "fowler-event-sourcing"],
    "One Question Per Diagram": ["c4model"],
    "Boundary First": ["c4model"],
    "Label Every Edge": ["c4model"],
    "Versioned Diagram": ["fowler-continuous-integration"],
    "Model the Tool": ["c4model"],
    "Reversibility": ["fowler-parallel-change"],
    "Independent Rollback": ["fowler-parallel-change"],
    "Cutover Plan": ["fowler-strangler-fig"],
    "End Date": ["fowler-technical-debt"],
    "Tested Property": ["thoughtworks-fitness"],
    "Distributed Fallacies": ["wikipedia-fallacies-distributed"],
    "Slow Failure": ["aws-backoff"],
    "Shared Pool": ["aws-queue-backlogs-pool"],
    "Abort Condition": ["fowler-canary-release"],
    "Graceful Degradation": ["aws-queue-backlogs"],
    "Late Breaker": ["fowler-circuit-breaker"],
    "Caller Need": ["fowler-event-driven"],
    "Shared Database Ban": ["fowler-integration-database"],
    "Chain Cost": ["fowler-microservices"],
    "Unknown Fields": ["fowler-consumer-driven-contracts"],
    "Owner Decides": ["fowler-bounded-context", "fowler-consumer-driven-contracts"],
    "Tenant Key": ["azure-multitenant-overview"],
    "Filter Forgotten": ["azure-multitenant-overview"],
    "Noisy Tenant": ["azure-noisy-neighbor"],
    "Isolation Cost": ["azure-tenancy-models"],
    "Tenant Test": ["azure-multitenant-overview"],
    "Unit Economics": ["fowler-serverless"],
    "Capacity Model": ["aws-queue-backlogs-scaling"],
    "Right Resource": ["wikipedia-scalability"],
    "Cheap Levers": ["fowler-microservice-premium"],
    "Negative Scaling": ["aws-queue-backlogs-scaling"],
}

OVERRIDES = {name: {"src": src} for name, src in _SRC.items()}
for _name, _law in NEW_LAWS.items():
    OVERRIDES[_name].update(_law)

GUIDES = [
    {
        "id": "adr/record-what-was-decided",
        "component": "ADR",
        "title": "Record decisions with status, rationale and dates",
        "description": "A dated record in the repo, context and alternatives, a status field, and supersession instead of editing.",
        "when": ["a significant choice is made", "a new team member asks why", "an old decision needs reversing"],
        "do": [
            "Write a dated record for every significant decision in the repository.",
            "State the context, the alternatives considered and the rationale.",
            "Mark the status: proposed, accepted, deprecated or superseded.",
            "Reverse a decision with a new record that supersedes the old one.",
        ],
        "code": [["python", "from datetime import date\n\nRECORDS = []\n\ndef record(title, context, decision, alternatives, rationale):\n    entry = {'id': len(RECORDS) + 1, 'title': title, 'status': 'proposed',\n             'date': date.today().isoformat(), 'context': context,\n             'alternatives': alternatives, 'rationale': rationale, 'decision': decision}\n    RECORDS.append(entry)\n    return entry\n\nentry = record('Use the outbox for event publishing',\n               'Commits and publishes are separate durability domains',\n               'Write the event in the same transaction as the state',\n               alternatives=['publish after commit', 'dual-write with retries'],\n               rationale='rollback cannot silently drop the event')\nprint(entry['id'], entry['status'], entry['date'])\nentry['status'] = 'accepted'\nprint('supersede instead of edit:', {'id': entry['id'], 'status': 'superseded'})"]],
        "pitfalls": [
            "Decision made in chat only → the next team re-litigates it with worse information.",
            "Record with no status → accepted decisions and rejected ideas look identical.",
            "Old record edited after reversal → the reason for the change disappears.",
            "Choice recorded without alternatives → nothing left to re-evaluate when constraints change.",
        ],
        "verify": [
            "Every significant decision has a dated record in the repository.",
            "Context, alternatives and rationale are all present.",
            "Status is readable on every record.",
            "Reversals are new records that supersede the old one.",
        ],
        "sources": ["nygard-adrs", "adr-home"],
    },
    {
        "id": "boundaries/own-every-flow-end-to-end",
        "component": "Boundaries",
        "title": "Own each flow end to end and guard its boundary",
        "description": "Seams that carry independent change, one owner per capability, enforced boundaries, proven by replacement.",
        "when": ["two services share a table", "a boundary is drawn but nothing checks it", "a flow spans four teams"],
        "do": [
            "Draw a boundary only where the two sides change independently.",
            "Assign one owner to the whole flow, interface, logic and data.",
            "Enforce the boundary at runtime, not only in the diagram.",
            "Prove the boundary by replacing one side without touching the other.",
        ],
        "code": [["python", "class Orders:\n    # One owner owns interface, logic and data for this capability.\n    def __init__(self, table):\n        self.table = table\n\n    def place(self, order):\n        if order['total'] < 0:\n            raise ValueError('boundary check, not diagram comment')\n        self.table.append(order)\n        return order['id']\n\norders = Orders([])\nprint(orders.place({'id': 'o1', 'total': 20}))\n\n# Proof by replacement: a second implementation satisfies the same boundary.\nclass OrdersFromCache(Orders):\n    def place(self, order):\n        return f'cached:{order[\"id\"]}'\n\nprint(OrdersFromCache([]).place({'id': 'o2', 'total': 5}))\nprint('a shared table written by two services would dissolve this boundary')"]],
        "pitfalls": [
            "Boundary drawn over code that always changes together → a seam with no load.",
            "Interface owned by one team, data by another → no one can change the flow alone.",
            "Boundary in the diagram only → it erodes at the first deadline.",
            "Mirror copy added without measuring lag and rebuild cost → a second system nobody budgeted.",
        ],
        "verify": [
            "Each boundary separates sides that change independently.",
            "Each capability has one owner from interface to data.",
            "Boundary rules are enforced at runtime.",
            "One side has been replaced without changing the other.",
            "Any mirror states its lag and rebuild cost.",
        ],
        "sources": ["fowler-bounded-context", "wikipedia-end-to-end", "fowler-integration-database"],
    },
    {
        "id": "consistency-models/name-the-guarantee-per-operation",
        "component": "Consistency Models",
        "title": "Name the guarantee per operation and dedupe consumers",
        "description": "CAP as a per-decision tradeoff, consistency per operation, idempotent consumers, self-sequencing, measured convergence, committed publish.",
        "when": ["a replica is read after a write", "a consumer may receive duplicates", "ordering is assumed from the broker"],
        "do": [
            "Decide CAP for the store explicitly rather than assuming all three.",
            "State the consistency guarantee per operation, not per system.",
            "Give consumers a dedupe key so at-least-once delivery is safe.",
            "Carry the sequence in the message so ordering survives transport.",
            "Measure convergence and publish from the committed log.",
        ],
        "code": [["python", "import hashlib\n\ndef dedupe(message_id, payload, seen):\n    fingerprint = hashlib.sha256(str(sorted(payload.items())).encode()).hexdigest()\n    if message_id in seen:\n        return 'duplicate'                      # at-least-once means consumers dedupe\n    seen.add(message_id)\n    return f'applied {fingerprint[:8]}'\n\nseen = set()\nprint(dedupe('m1', {'order': 'o1'}, seen))\nprint(dedupe('m1', {'order': 'o1'}, seen))\n\n# Self-sequencing: the message carries its position, not the transport's order.\nmessages = [{'seq': 1, 'body': 'created'}, {'seq': 2, 'body': 'paid'}]\nstate = None\nfor message in sorted(messages, key=lambda m: m['seq']):\n    state = message['body']\nprint('state after ordered replay:', state)\nprint('per-operation guarantee: read-your-writes on /orders/{id}, eventual on /reports')"]],
        "pitfalls": [
            "CAP treated as three simultaneous claims → strong consistency and availability assumed together.",
            "Consistency demanded everywhere → either unavailable or expensive.",
            "Exactly-once assumed → a duplicate write on every retry.",
            "Ordering expected from transport → a partitioned consumer applies them wrongly.",
            "Publish inside the request → a rollback silently drops the event.",
        ],
        "verify": [
            "Each operation's consistency guarantee is written down.",
            "Consumers dedupe by key and are idempotent.",
            "Messages carry their own sequence.",
            "Convergence is measured, not assumed.",
            "Events publish from the committed log.",
        ],
        "sources": ["wikipedia-cap-theorem", "aws-idempotent-apis", "kleppmann-locking"],
    },
    {
        "id": "contracts/tolerant-reader-with-tested-contract",
        "component": "Contracts",
        "title": "Tolerant readers with a tested compatibility contract",
        "description": "Additive changes absorbed, declared presence and failure behaviour, major versions for breaks, contract tests on both sides.",
        "when": ["a field is added, removed or renamed", "a consumer crashes on an unknown field", "two teams share an interface"],
        "do": [
            "Ignore unknown fields so additive changes are non-events.",
            "Declare which fields are required and state the failure behaviour.",
            "Reserve breaking changes for a new major version.",
            "Run contract tests in both pipelines before release.",
        ],
        "code": [["python", "CONTRACT = {'fields': {'id': True, 'name': True, 'nickname': False}}\n\ndef tolerant_read(payload):\n    unknown = set(payload) - set(CONTRACT['fields'])\n    # Unknown fields are ignored, never fatal: additive changes are non-events.\n    required = {k for k, required in CONTRACT['fields'].items() if required}\n    missing = required - set(payload)\n    if missing:\n        return 422, f'missing required fields: {sorted(missing)}'   # declared, not invented\n    return 200, {'data': payload, 'ignored': sorted(unknown)}\n\nprint(tolerant_read({'id': 1, 'name': 'Ann', 'nickname': None}))\nprint(tolerant_read({'id': 1, 'name': 'Ann', 'nickname': 'A', 'plan': 'pro'}))\nprint(tolerant_read({'name': 'Ann'}))\nprint('breaking change → new major version + migration window')"]],
        "pitfalls": [
            "Consumer rejects unknown fields → every additive producer change becomes an outage.",
            "Presence assumed → a missing field crashes the reader instead of being declared.",
            "Field renamed in place → consumers built against the old contract break silently.",
            "Failure behaviour unstated → every caller invents its own.",
            "Contract tested only on the producer side → the consumer's assumption ships untested.",
        ],
        "verify": [
            "Consumers ignore unknown fields.",
            "Required and optional fields are declared.",
            "Breaking changes require a major version.",
            "Contract tests run in both pipelines.",
        ],
        "sources": ["fowler-consumer-driven-contracts", "json-schema-object", "semver"],
    },
    {
        "id": "data-ownership/one-writer-and-a-detected-copy",
        "component": "Data Ownership",
        "title": "One writer per fact and a drift-checked copy",
        "description": "Single writer owns the fact, totals derived once, joins across services costed, copies with stated lag and drift detection.",
        "when": ["two services update the same table", "readers recompute the same total", "a reporting copy is queried"],
        "do": [
            "Give every fact one owning writer.",
            "Recompute derived totals once, from the owning write side.",
            "Cost cross-service joins as latency and partial failures.",
            "State a copy's lag and reconcile it against the source on a schedule.",
        ],
        "code": [["python", "SOURCE = {'orders': [{'id': 'o1', 'total': 20}, {'id': 'o2', 'total': 5}]}\nREPLICA = {'orders': [{'id': 'o1', 'total': 20}], 'lag_seconds': 30, 'checked_at': 0}\n\nSOURCE['orders'].append({'id': 'o3', 'total': 7})      # replica not yet refreshed\nprint('source total:', sum(r['total'] for r in SOURCE['orders']))\nprint('copy total:', sum(r['total'] for r in REPLICA['orders']), f\"(lag {REPLICA['lag_seconds']}s)\")\n\ndef reconcile(replica, source):\n    source_total = sum(r['total'] for r in source['orders'])\n    copy_total = sum(r['total'] for r in replica['orders'])\n    return 200 if source_total == copy_total else 409, {'source': source_total, 'copy': copy_total}\n\nprint('drift check:', reconcile(REPLICA, SOURCE))"]],
        "pitfalls": [
            "Two writers to one fact → two truths that disagree later.",
            "Each reader deriving the total → divergent answers to the same question.",
            "Join split across services → latency and partial failures where one query used to be.",
            "Copy presented as current → a second source of truth with no stated lag.",
            "Drift undetected → the first person to notice is a customer.",
        ],
        "verify": [
            "Every fact has one owning writer.",
            "Derived totals are computed once from the write side.",
            "Cross-service joins are costed explicitly.",
            "Copies state their lag and are reconciled on a schedule.",
        ],
        "sources": ["fowler-cqrs", "fowler-event-sourcing", "fowler-reporting-database"],
    },
    {
        "id": "diagrams/one-question-per-diagram",
        "component": "Diagrams",
        "title": "One question per diagram, boundary first, edges labelled",
        "description": "System-level diagrams start at the boundary, every edge is labelled, the model is kept as checkable text and versioned.",
        "when": ["an architecture diagram is drawn or reviewed", "a new team joins", "a diagram stops matching the system"],
        "do": [
            "Draw one question per diagram at one level of abstraction.",
            "Start at the system boundary and what lies outside it.",
            "Label every edge with who initiates it and what travels across it.",
            "Keep the model as structured text and generate the diagrams from it.",
            "Version the diagrams so they change with the system they describe.",
        ],
        "code": [["python", "MODEL = {\n    'system': 'Reporting API',\n    'externals': ['Analyst', 'Identity provider'],\n    'edges': [\n        {'from': 'Analyst', 'to': 'Reporting API', 'protocol': 'HTTPS', 'meaning': 'query'},\n        {'from': 'Reporting API', 'to': 'Identity provider', 'protocol': 'OIDC', 'meaning': 'authenticate'},\n    ],\n}\n\ndef check(model):\n    for edge in model['edges']:\n        for field in ('from', 'to', 'protocol', 'meaning'):\n            assert edge.get(field), f'unlabelled edge: {edge}'      # every edge is labelled\n    return 'model is complete'\n\nprint(check(MODEL))\nprint('rendered from text, so the diagram can be diffed and reviewed')"]],
        "pitfalls": [
            "One diagram for deployment, data flow and classes → it answers none of them.",
            "Starting at classes → the boundaries that actually fail are hidden.",
            "Unlabelled arrows → read as calls, events or dependencies in either direction.",
            "Diagram drawn once in a graphics tool → it cannot be reviewed or regenerated.",
            "Diagram outside version control → accurate for one afternoon.",
        ],
        "verify": [
            "Each diagram answers one question at one abstraction level.",
            "The system boundary and its externals come first.",
            "Every edge names its initiator, protocol and meaning.",
            "The model is structured text, generated from code or data.",
            "Diagrams are versioned with the system.",
        ],
        "sources": ["c4model", "fowler-continuous-integration"],
    },
    {
        "id": "evolution/stage-every-migration",
        "component": "Evolution",
        "title": "Stage migrations with independent rollback and an end date",
        "description": "Reversible choices get less analysis, parallel change with independent rollback, staged cutover, dated dual paths, tested properties.",
        "when": ["a schema or service is replaced", "a migration ships with no rollback", "a dual path runs for months"],
        "do": [
            "Match analysis depth to reversibility: irreversible choices get the deep analysis.",
            "Keep schema and code changes separately rollback-able.",
            "Move traffic in stages, measuring and reverting between them.",
            "Put an end date on every dual path.",
            "Turn architectural properties into executable tests.",
        ],
        "code": [["python", "SCHEMA = {'orders': ['id', 'total']}\nCODE_READS = ['id', 'total']\n\ndef stage(cutover_fraction):\n    # Old and new coexist; each stage can be rolled back on its own.\n    print(f'traffic through new path: {cutover_fraction:.0%}')\n    if cutover_fraction < 1.0:\n        print('rollback available: schema and code independently')\n    return True\n\nfor fraction in (0.05, 0.5, 1.0):\n    stage(fraction)\n\nDEBT = {'dual_path': 'orders v1 and v2', 'end_date': '2027-03-31', 'owner': 'orders-team'}\nprint('dual path retired by', DEBT['end_date'], '(no end date = two systems)')\n\ndef fitness_latency(p95_ms, limit=400):\n    return 200 if p95_ms <= limit else 409, f'p95 {p95_ms}ms vs limit {limit}ms'\n\nprint('tested property:', fitness_latency(320))"]],
        "pitfalls": [
            "Deep analysis spent on a reversible choice → speed lost where risk was low.",
            "Schema and code changed in one step → no independent rollback.",
            "Big-bang cutover → every small mistake becomes a full outage.",
            "Dual path without an end date → two systems maintained forever.",
            "Architectural property untested → a wish, not a guarantee.",
        ],
        "verify": [
            "Analysis depth matches reversibility.",
            "Schema and code roll back independently.",
            "Traffic moves in staged, measurable, reversible cutover.",
            "Every dual path has an end date and an owner.",
            "Architectural properties run as tests.",
        ],
        "sources": ["fowler-parallel-change", "fowler-strangler-fig", "fowler-technical-debt"],
    },
    {
        "id": "failure-modes/timeout-degrade-and-open-the-breaker",
        "component": "Failure Modes",
        "title": "Design for unreliable networks and fail fast",
        "description": "Fallacies respected, slow failure bounded by timeouts, separate pools, abort conditions, graceful degradation, early breakers.",
        "when": ["a dependency is slow rather than down", "one pool serves every dependency", "an experiment starts with no abort rule"],
        "do": [
            "Design as if the network is unreliable, latency non-zero and bandwidth finite.",
            "Bound slow failure with timeouts so resources are not held.",
            "Separate pools so the slowest dependency cannot set everyone's throughput.",
            "Write the abort condition before an experiment starts.",
            "Shed less-important work under overload instead of serving everything slower.",
            "Open the breaker before the queue, not after.",
        ],
        "code": [["python", "import random\n\nPOOLS = {'payments': {'in_use': 0, 'cap': 5}, 'reports': {'in_use': 0, 'cap': 5}}\nBREAKER = {'payments': {'state': 'closed', 'failures': 0}}\n\ndef call(dependency, work):\n    pool = POOLS[dependency]                       # separate pools: one slow path cannot starve another\n    if pool['in_use'] >= pool['cap']:\n        return 503, 'shed: pool exhausted'\n    pool['in_use'] += 1\n    try:\n        result = work(random.uniform(0, 3))       # seconds\n        if result > 2:\n            BREAKER[dependency]['failures'] += 1\n        return 200, f'{dependency} ok'\n    finally:\n        pool['in_use'] -= 1\n\nprint(call('payments', lambda delay: delay))\nprint(call('reports', lambda delay: 0.1))         # unaffected by the slow path\nprint('abort condition: error rate > 5% or p95 > 800ms for 10 minutes')"]],
        "pitfalls": [
            "Network treated as reliable → retries assume the first request never landed.",
            "Slow dependency holds resources → threads and connections pile up.",
            "One pool for all dependencies → the slowest sets the throughput of all.",
            "Experiment without an abort condition → a scheduled outage.",
            "Breaker opens late → the queue is already full.",
        ],
        "verify": [
            "Timeouts bound every remote call.",
            "Dependency pools are separate and bounded.",
            "Every experiment has a written abort condition.",
            "Overload is answered by shedding, not by slowing everything.",
            "The breaker opens before the queue forms.",
        ],
        "sources": ["wikipedia-fallacies-distributed", "aws-backoff", "aws-queue-backlogs"],
    },
    {
        "id": "integration-style/choose-by-caller-need",
        "component": "Integration Style",
        "title": "Choose integration by the caller's need and cost the chain",
        "description": "Request-response or events by whether an answer is needed, one owner per model, no shared databases, chain latency counted.",
        "when": ["a service-to-service flow is designed", "two services share a database", "a request fans out through many hops"],
        "do": [
            "Choose events when no answer is needed and request-response when it is.",
            "Let the owner of the data decide its model; negotiate the contract.",
            "Ban other services writing to a service's database.",
            "Count the chain's latency and availability before adding a hop.",
        ],
        "code": [["python", "def choose_integration(needs_answer):\n    return 'request-response' if needs_answer else 'event'\n\nprint(choose_integration(False), '- audit trail: fire and forget')\nprint(choose_integration(True), '- checkout total: caller needs the number')\n\nOWNERSHIP = {'orders': 'orders-team', 'customers': 'identity-team'}\nOTHER_SERVICE_READING = 'reports-team'\nprint('owner decides the model:', OWNERSHIP['orders'])\nprint('other services read through the interface, never its tables')\n\nCHAIN = [{'service': 'gateway', 'ms': 5, 'uptime': 0.999},\n         {'service': 'orders', 'ms': 40, 'uptime': 0.999},\n         {'service': 'payments', 'ms': 60, 'uptime': 0.995}]\nprint('chain latency:', sum(hop['ms'] for hop in CHAIN), 'ms')\nprint('chain availability:', round(__import__('math').prod(hop['uptime'] for hop in CHAIN), 4))"]],
        "pitfalls": [
            "Events forced where an answer is needed → the caller invents polling.",
            "Consumer dictating the owner's schema → one consumer's convenience becomes every consumer's constraint.",
            "Another service writing to the database → the boundary dissolves without a vote.",
            "Chain assumed to be one call → latency and availability multiply.",
            "Consumers rejecting unknown fields → additive changes become outages.",
        ],
        "verify": [
            "Each integration choice follows the caller's need for an answer.",
            "The data owner shapes the model.",
            "No service writes to another's database.",
            "Chain latency and availability are counted.",
            "Consumers tolerate unknown fields.",
        ],
        "sources": ["fowler-event-driven", "fowler-microservices", "fowler-consumer-driven-contracts"],
    },
    {
        "id": "multi-tenancy/tenant-key-filter-and-test",
        "component": "Multi Tenancy",
        "title": "Carry the tenant key, filter and test every path",
        "description": "Tenant in every key and filter, per-tenant limits, isolation bought with measured cost, multi-tenant tests.",
        "when": ["a cache key or query is written", "one tenant's batch job slows everyone", "an isolation level is chosen"],
        "do": [
            "Put the tenant in every cache key and every query filter.",
            "Limit each tenant so one batch job cannot starve the rest.",
            "Choose isolation by measured operational cost and requirement.",
            "Test with more than one tenant to catch the missing filter.",
        ],
        "code": [["python", "CACHE = {}\nROWS = [{'tenant': 'a', 'report': 'r1'}, {'tenant': 'b', 'report': 'r2'}]\nQUOTA = {'a': {'batch_rows': 5}, 'b': {'batch_rows': 5}}\n\nCROSS_TENANT = []\nfor row in ROWS:\n    key = (row['tenant'], 'reports')                 # tenant is part of the key\n    CACHE.setdefault(key, []).append(row['report'])\n\nprint(CACHE[('a', 'reports')], CACHE[('b', 'reports')])\n\n# No tenant in the filter: the leak this test exists to catch.\nfor row in ROWS:\n    if row['tenant'] not in ('a',):\n        CROSS_TENANT.append(row)\nprint('without a tenant filter, cross-tenant rows appear:', bool(CROSS_TENANT))\nprint('per-tenant quota:', QUOTA['a']['batch_rows'], 'rows of batch work')"]],
        "pitfalls": [
            "Cache key without tenant → one customer is served another's record.",
            "Forgotten WHERE clause → a leak waiting for a support ticket.",
            "One tenant's batch job unlimited → every other customer starves.",
            "Isolation chosen without measuring cost → operational cost with no requirement.",
            "Single-tenant test suite → the missing filter ships unnoticed.",
        ],
        "verify": [
            "Every cache key includes the tenant.",
            "Every query filters by tenant, with tests proving it.",
            "Per-tenant limits bound noisy neighbours.",
            "Isolation is chosen against measured cost.",
            "Tests run with more than one tenant.",
        ],
        "sources": ["azure-multitenant-overview", "azure-noisy-neighbor", "azure-tenancy-models"],
    },
    {
        "id": "scaling/model-capacity-before-buying",
        "component": "Scaling",
        "title": "Model capacity and scale the measured limit",
        "description": "Unit economics tracked, capacity computed, the limiting resource identified, cheap levers first, bottlenecks that worsen with instances.",
        "when": ["more instances are proposed", "a queue grows under load", "cost per request is unknown"],
        "do": [
            "Track cost per unit of work, not just technical throughput.",
            "Model capacity from measured rate, latency and headroom.",
            "Identify the resource that actually limits the work before scaling it.",
            "Try cheap levers before expensive ones.",
            "Check for bottlenecks that get worse as instances are added.",
        ],
        "code": [["python", "RATE_PER_SEC, LATENCY_SEC, HEADROOM = 120.0, 0.25, 0.3\nIN_FLIGHT = RATE_PER_SEC * LATENCY_SEC\nprint('in-flight work:', IN_FLIGHT, f'-> capacity with {HEADROOM:.0%} headroom: {IN_FLIGHT * (1 + HEADROOM):.1f}')\n\nLIMITS = {'cpu': 0.35, 'db_pool': 0.92, 'bandwidth': 0.30}\nlimiting = max(LIMITS, key=LIMITS.get)\nprint('limiting resource:', limiting, f'({LIMITS[limiting]:.0%}) — scaling compute changes nothing')\n\nprint('cheap levers first: cache, index, batch; expensive last: rewrite, shard')\nprint('negative scaling: two writers onto one shared queue can slow each other')\nprint('unit economics: cost per 1,000 requests tracked, not just throughput')"]],
        "pitfalls": [
            "Scale without unit economics → a different failure, only faster.",
            "Capacity from intuition → the first measurement happens during the incident.",
            "Scaling the wrong resource → expensive and changes nothing.",
            "Expensive levers first → cost paid where a cache or index would do.",
            "Instances added against a shared bottleneck → throughput falls.",
        ],
        "verify": [
            "Cost per unit of work is tracked.",
            "Capacity is computed from measurements with headroom.",
            "The limiting resource is named before scaling.",
            "Cheap levers are tried before expensive ones.",
            "The system is checked for bottlenecks that worsen with scale.",
        ],
        "sources": ["fowler-serverless", "wikipedia-scalability", "aws-queue-backlogs-scaling"],
    },
]

_TRIMS = {
    "Cross-Join Cost": {
        "why": "A join the database used to do becomes several network calls plus partial-failure handling, with a tail and a failure mode.",
        "do": "Move the data, duplicate deliberately, or accept the join's latency and failure cost explicitly.",
    },
}
for _name, _trim in _TRIMS.items():
    OVERRIDES.setdefault(_name, {}).update(_trim)

_TRIMS.update({
    "CAP Tradeoff": {
        "why": "During a partition a store must choose between consistency and availability; the third guarantee is the one that cannot be had.",
        "do": "Decide which two the store provides and write down what callers lose in a partition.",
    },
    "Distributed Fallacies": {
        "why": "Reliable networks, zero latency and infinite bandwidth hold in a process and not across the wire, so error handling and timeouts are design.",
        "do": "Treat every remote call as unreliable and bound its latency, bandwidth and failure cost.",
    },
})

for _name, _trim in _TRIMS.items():
    OVERRIDES.setdefault(_name, {}).update(_trim)
