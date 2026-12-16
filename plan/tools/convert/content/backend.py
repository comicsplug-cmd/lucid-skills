"""backend: Wave 0 conversion content (evidence backfilled from live sources, 2026-12-15).

Seven map laws are new in v4 and authored here: Error Path, Ticket Reference, Bypass Pattern,
Cardinality Budget, Tie Breaker, Intermediary Rule, Compatibility Rule.
"""

META = {
    "description": (
        "HTTP service contracts and the behaviour behind them: resources, status codes, "
        "pagination, filtering, caching, idempotency, concurrency control, rate limiting, "
        "resilience, async delivery, file transfer, versioning, errors and observability. "
        "MANDATORY: consult before designing or reviewing an endpoint, a queue consumer or the "
        "behaviour behind an API. Trigger immediately for: REST resource and URL design, 4xx/5xx "
        "and problem details, cursors and offsets, ETag/If-None-Match/Vary/Cache-Control, "
        "idempotency keys, optimistic locking and 409/412, 429 and Retry-After, timeouts, "
        "backoff, jitter and circuit breakers, at-least-once delivery, dead letters, "
        "transactional outbox, uploads and presigned URLs, deprecation and sunset, "
        "trace context, metrics cardinality and tail sampling. "
        "DO NOT trigger for: schema and query tuning (database), client-side data fetching "
        "(web), system-wide boundaries (architecture), deployment mechanics (devops)."
    )
}

BREAKS = {
    # Async Delivery
    "Backpressure": "A bounded, monitored buffer may smooth short bursts; an unbounded queue between a fast producer and a slow consumer is the defect.",
    "Dead Letter": "A transient failure with a known recovery time may retry longer before parking; retrying forever with no owner or review path is the defect.",
    "Delivery Semantics": "A handler that is naturally idempotent, such as a set-to-value write, may skip the dedupe table; assuming exactly-once from the broker is the defect.",
    "Dual Write": "A read-only projection rebuilt from scratch may publish without a transaction; committing state and publishing the event in separate durability domains is the defect.",
    "Per-Key Ordering": "A single-partition topic may accept global order at a known throughput cost; promising global order across partitions is the defect.",
    # Concurrency Control
    "Lost Update": "An append-only write with no read-modify-write needs no version check; overwriting a value read earlier without one is the defect.",
    "Little's Law": "A hard platform cap may set a lower bound than the formula; sizing concurrency by guesswork instead of measured rate and latency is the defect.",
    "Conflict Response": "A 409 whose client is documented to refetch may omit the body when the edit is reproducible; discarding the client's unsaved change by default is the defect.",
    "Orphaned Lock": "A database lock held inside one transaction ends with that transaction; a lock with no expiry or fencing across crashes is the defect.",
    "Request Shape": "A whole-object PUT with an If-Match version check may stay; blind whole-object writes that drop unseen fields are the defect.",
    # Errors
    "Stable Code": "A human-only diagnostic field may carry free prose; clients forced to parse message text to branch are the defect.",
    "Status Line": "An internal RPC with no intermediaries may rely on its own envelope; HTTP bodies that contradict the status are the defect.",
    "Error Path": "A validation error inside a successful batch item may use the item's shape; an unshaped, undocumented error response is the defect.",
    "Ticket Reference": "A client-side validation error with no server work may omit the identifier; a server failure the user cannot quote to support is the defect.",
    # File Transfers
    "Declared Type": "A trusted internal channel with authenticated producers may trust the header; accepting a browser's declared type as the real type is the defect.",
    "Early Limit": "A small, authenticated internal upload may enforce limits in application code; discovering the limit after the bytes arrive is the defect.",
    "Private Store": "A deliberately public asset needs no signature at all; treating a signed URL as authorisation on a public bucket is the defect.",
    "Bypass Pattern": "A toy deployment may proxy small uploads through the API; bypassing authorisation or confirmation along with the bytes is the defect.",
    # Filtering
    "Allowlisting": "A fixed set of named query parameters is already an allowlist; exposing arbitrary column names or raw expressions is the defect.",
    "Filter Plan": "A tiny table scanned deliberately may ship without a new index; a filter whose plan was never read is the defect.",
    "Inherited Ordering": "A collection documented as unordered may skip the tiebreaker; paginating a sort with ties is the defect.",
    "Rejected Filter": "A documented ignore-unknown-parameters policy may be kept for compatibility; silently returning the unfiltered collection is the defect.",
    # HTTP Caching
    "Cache Key": "A response that never varies by header needs no Vary; varying content under an unchanged key is the defect.",
    "Validator": "A no-store response needs no validator; a cacheable response without one pays full bytes on every check.",
    "Shared Cache": "Truly public, caller-independent content may be shared; caller-derived content without private is the defect.",
    "Purge Race": "A low-stakes cache may purge and tolerate a brief stale window; relying on purge for correctness is the defect.",
    # Idempotency
    "Key Reuse": "A key scoped to a deduplicated read may be reused freely; treating a changed payload under one key as a new write is the defect.",
    "Shared Key Store": "A single-instance service may keep keys in memory with the limit documented; per-process keys behind a load balancer are the defect.",
    "Stored Response": "An operation whose result is trivially recomputable may skip the body; returning a fresh or conflicting result to a retry is the defect.",
    "Unknown Attempt": "A safe read needs no key at all; retrying a write without an identity for the attempt is the defect.",
    # Observability
    "Cardinality Budget": "A bounded enum label such as status or method is expected; unbounded ids as label values are the defect.",
    "Surviving Identifier": "A single-process service may use its own log correlation; an id dropped at a service boundary is the defect.",
    "User Signal": "A cause alert may exist as a dashboard or ticket, not a page; paging on CPU while the error rate burns is the defect.",
    "Late Sample": "Head sampling may remain for cheap high-volume debugging; sampling that discards errors and slow traces is the defect.",
    # Pagination
    "Cursor": "A static, append-never dataset may use offsets; drifting pages over a changing collection are the defect.",
    "Tie Breaker": "A sort key already unique needs no extra column; a cursor over a non-unique sort is the defect.",
    "Opacity": "A documented, versioned token format may be public; clients decoding base64 into storage details are the defect.",
    "Deferred Pagination": "A collection with a hard, small maximum may return everything; an unbounded collection shipped without pagination is the defect.",
    # Rate Limiting
    "Limited Unit": "Endpoints with genuinely uniform cost may count requests; one flat request rate over cheap and costly work is the defect.",
    "Local Counter": "A single-process deployment may count locally with the caveat documented; per-process counters behind replicas are the defect.",
    "Retry Window": "A client under your own control may implement its own schedule; refusing without Retry-After is the defect.",
    "Traffic Shape": "A single well-known client class may use one window; one algorithm imposed on interactive and batch traffic is the defect.",
    # Resilience
    "Backoff": "A short, bounded retry burst for a blip is the intended case; retrying through a long outage without a breaker is the defect.",
    "Deadline": "A batch job with its own outer deadline may relax a hop timeout; an unbounded wait on a dependency is the defect.",
    "Retry Multiplication": "One documented retrying layer with a known budget may multiply deliberately; independent retries at every layer are the defect.",
    "Synchronised Wave": "A single client's retries need no jitter; many clients backing off on the same schedule are the defect.",
    # Resources
    "Containment": "A child that truly cannot exist without its parent may nest one level; deep nesting used as a query language is the defect.",
    "Opaque Identifier": "An integer id may be stored as one internally; clients doing arithmetic on path identifiers are the defect.",
    "Predictable URL": "A genuinely verb-shaped operation may use a custom method; inventing per-endpoint naming conventions is the defect.",
    "Ruled Transition": "A free-form field edit with no invariants may stay a patch; a state change with rules smuggled into a field write is the defect.",
    # Status Codes
    "Existence Disclosure": "An authorised caller may be told 403 to explain the denial; revealing existence to an unentitled caller is the defect.",
    "Intermediary Rule": "A private API with no intermediaries may rely on body detail; a status chosen only for the body's sake is the defect.",
    "Next Question": "A code may carry extra diagnostic headers for operators; leaving the client unable to tell retry from fix is the defect.",
    "Partial Outcomes": "An all-or-nothing batch may fail with one status; reporting a half-succeeded batch as one clean outcome is the defect.",
    # Versioning
    "Compatibility Rule": "A private API with one coordinated consumer may break in lockstep; silent breaking changes to a published contract are the defect.",
    "End Date": "An experimental API labelled unstable may change without a schedule; deprecating with no sunset date is the defect.",
    "Invisible Client": "A server-only consumer you deploy yourself can be migrated at will; retiring a contract while installed clients still call it is the defect.",
    "Visible Changelog": "An internal API with one team may announce changes in chat; changes invisible at the contract's own home are the defect.",
}

NEW_LAWS = {
    "Error Path": {
        "law": "The error response is a designed contract, not an accident of the framework.",
        "why": "An unshaped stack trace or HTML page forces the client to parse accidents, and every framework change becomes a breaking change.",
        "do": "Design the error body with the same care as the success body: stable type, human detail and a per-occurrence instance.",
    },
    "Ticket Reference": {
        "law": "A failure the user can report carries an identifier the operator can find.",
        "why": "A user quoting 'it failed' gives support nothing to search; a correlation id turns the report into one log or trace lookup.",
        "do": "Return a request or trace identifier on failures and print it where the user reports the problem.",
    },
    "Bypass Pattern": {
        "law": "A direct upload bypasses the API for the bytes, never for the authorisation.",
        "why": "Moving the bytes straight to storage removes the bandwidth cost, but the decision about who may upload what still belongs to the service.",
        "do": "Issue a constrained signed URL from the API and confirm the object before treating the upload as real.",
    },
    "Cardinality Budget": {
        "law": "Every label value multiplies the number of metric series.",
        "why": "A label holding a user or request id creates a series per distinct value, so the monitoring system's cost grows with traffic, not with insight.",
        "do": "Budget labels to a small bounded set and move per-request identifiers into logs and traces.",
    },
    "Tie Breaker": {
        "law": "A cursor requires a total order, so ties end with a unique key.",
        "why": "Two rows sharing the sort value give the cursor no stable place between them, and rows jump or vanish between pages.",
        "do": "Append the primary key to the sort and encode both values in the cursor.",
    },
    "Intermediary Rule": {
        "law": "The status code is the part every intermediary acts on.",
        "why": "Caches, proxies, retries and load balancers see the code and not the body, so a wrong code makes them cache, retry or route the wrong thing.",
        "do": "Choose the code for what intermediaries must do, then let the body explain to the client.",
    },
    "Compatibility Rule": {
        "law": "A published contract changes only in compatible ways until a new major version.",
        "why": "Clients are compiled against the old contract, so removing or renaming a field breaks binaries that cannot be redeployed with the server.",
        "do": "Add rather than remove, and reserve breaking changes for a versioned contract with a migration window.",
    },
}

_SRC = {
    "Backpressure": ["wikipedia-flow-control"],
    "Dead Letter": ["aws-sqs-dlq"],
    "Delivery Semantics": ["aws-sqs-delivery", "aws-sqs-dedupe"],
    "Dual Write": ["outbox-pattern"],
    "Per-Key Ordering": ["aws-sqs-fifo"],
    "Lost Update": ["mdn-if-match", "kleppmann-locking"],
    "Little's Law": ["wikipedia-littles-law"],
    "Conflict Response": ["mdn-409", "mdn-412"],
    "Orphaned Lock": ["kleppmann-locking"],
    "Request Shape": ["rfc5789", "mdn-if-match"],
    "Stable Code": ["rfc9457"],
    "Status Line": ["rfc9457", "rfc9110"],
    "Error Path": ["rfc9457"],
    "Ticket Reference": ["w3c-trace-context"],
    "Declared Type": ["mdn-content-type", "owasp-file-upload"],
    "Early Limit": ["gcs-policy-document", "owasp-file-upload"],
    "Private Store": ["aws-s3-public", "aws-s3-presign"],
    "Bypass Pattern": ["aws-s3-presign", "gcs-policy-document"],
    "Allowlisting": ["owasp-sqli"],
    "Filter Plan": ["pg-explain"],
    "Inherited Ordering": ["stripe-pagination"],
    "Rejected Filter": ["mdn-400"],
    "Cache Key": ["mdn-vary"],
    "Validator": ["mdn-etag", "mdn-if-none-match"],
    "Shared Cache": ["rfc9111"],
    "Purge Race": ["rfc9111"],
    "Key Reuse": ["stripe-idempotency"],
    "Shared Key Store": ["stripe-idempotency"],
    "Stored Response": ["stripe-idempotency"],
    "Unknown Attempt": ["rfc9110", "stripe-idempotency"],
    "Cardinality Budget": ["prometheus-instrumentation", "prometheus-cardinality"],
    "Surviving Identifier": ["w3c-trace-context"],
    "User Signal": ["sre-alerting"],
    "Late Sample": ["otel-tail-sampling"],
    "Cursor": ["stripe-pagination"],
    "Tie Breaker": ["stripe-pagination"],
    "Opacity": ["stripe-pagination"],
    "Deferred Pagination": ["semver"],
    "Limited Unit": ["ratelimit-headers"],
    "Local Counter": ["ratelimit-headers"],
    "Retry Window": ["rfc6585", "mdn-retry-after"],
    "Traffic Shape": ["ratelimit-headers", "rfc6585"],
    "Backoff": ["aws-builders-backoff", "fowler-circuit-breaker"],
    "Deadline": ["aws-builders-backoff"],
    "Retry Multiplication": ["aws-builders-backoff"],
    "Synchronised Wave": ["aws-builders-backoff"],
    "Containment": ["gcp-resources"],
    "Opaque Identifier": ["gcp-resources"],
    "Predictable URL": ["gcp-naming"],
    "Ruled Transition": ["gcp-custom-methods"],
    "Existence Disclosure": ["mdn-403"],
    "Intermediary Rule": ["rfc9110", "rfc9111"],
    "Next Question": ["mdn-503", "rfc9110"],
    "Partial Outcomes": ["mdn-207"],
    "Compatibility Rule": ["semver"],
    "End Date": ["rfc9745", "rfc8594"],
    "Invisible Client": ["rfc9745"],
    "Visible Changelog": ["keepachangelog"],
}

OVERRIDES = {name: {"src": src} for name, src in _SRC.items()}
for _name, _law in NEW_LAWS.items():
    OVERRIDES[_name].update(_law)

GUIDES = [
    {
        "id": "async-delivery/pace-dedupe-park",
        "component": "Async Delivery",
        "title": "Pace, dedupe and park queue messages",
        "description": "Bounded queues and demand signals, at-least-once handlers with dedupe keys, outbox in the same transaction, per-key order, owned dead letters.",
        "when": ["a queue grows without bound behind a slow consumer", "a broker redelivers a processed message", "the database committed but the event was never published"],
        "do": [
            "Bound every queue edge and decide the shed policy before the flood.",
            "Give each consumer a dedupe key and make replay produce the same result.",
            "Write the event in the same transaction as the state and let a relay publish it.",
            "Key messages by the entity the domain treats as sequential and scope order to it.",
            "Route exhausted retries to a dead-letter queue with a named owner and review path.",
        ],
        "code": [["python", "import sqlite3\nfrom collections import deque\n\nQUEUE = deque(maxlen=100)          # bounded edge: overflow sheds, never grows\nDEAD_LETTER = {'owner': 'billing-oncall', 'items': []}\n\ndb = sqlite3.connect(':memory:')\ndb.execute('CREATE TABLE outbox (id TEXT PRIMARY KEY, payload TEXT)')\ndb.execute('CREATE TABLE dedupe (key TEXT PRIMARY KEY)')\n\ndef handle(message):\n    if db.execute('SELECT 1 FROM dedupe WHERE key=?', (message['id'],)).fetchone():\n        return 'duplicate'           # at-least-once: replay is expected, not exceptional\n    with db:                         # state change and outbox event commit together\n        db.execute('INSERT INTO dedupe VALUES (?)', (message['id'],))\n        db.execute('INSERT INTO outbox VALUES (?,?)', (message['id'], message['payload']))\n    return 'processed'\n\ndef consume(message, attempts):\n    if attempts >= 5:\n        DEAD_LETTER['items'].append(message)   # parked for the named owner, not retried forever\n        return 'dead-lettered'\n    return handle(message)\n\nprint(consume({'id': 'm1', 'payload': 'charge', 'key': 'customer-7'}, attempts=1))\nprint(consume({'id': 'm1', 'payload': 'charge', 'key': 'customer-7'}, attempts=2))\nprint(consume({'id': 'm2', 'payload': 'refund', 'key': 'customer-7'}, attempts=5))\nprint('outbox rows:', db.execute('SELECT COUNT(*) FROM outbox').fetchone()[0])"]],
        "pitfalls": [
            "Unbounded buffer → the rate mismatch becomes memory pressure, then collapse.",
            "Publish after commit → a crash in between loses the event with no retry to close it.",
            "Exactly-once assumed → a lost acknowledgement looks like a lost message and reprocesses.",
            "Global order demanded → every partition serialises behind the slowest key.",
            "Dead letters without an owner → storage spent postponing a judgement nobody makes.",
        ],
        "verify": [
            "Every queue has a bound and a documented shed policy.",
            "Replaying a message returns the original outcome without re-executing.",
            "State and event commit in one transaction; a relay publishes.",
            "Ordering is scoped to the domain's sequential key.",
            "The dead-letter queue has an owner and a review path.",
        ],
        "sources": ["aws-sqs-delivery", "outbox-pattern", "aws-sqs-dlq"],
    },
    {
        "id": "concurrency-control/version-check",
        "component": "Concurrency Control",
        "title": "Check the version in the write and bound every lock",
        "description": "Optimistic concurrency with If-Match and field patches, current state on conflict, expiring locks, concurrency sized from Little's Law.",
        "when": ["two editors overwrite each other's changes", "a crashed worker leaves a lock behind", "a connection pool size is chosen by guesswork"],
        "do": [
            "Compare the version that was read inside the write itself.",
            "Send only changed fields and keep the version check as backstop.",
            "Return the current representation with 409 or 412 so the client can merge.",
            "Give locks an expiry or fencing token so a dead holder cannot block the next writer.",
            "Size concurrency from measured arrival rate times time in system.",
        ],
        "code": [["python", "import sqlite3\n\ndb = sqlite3.connect(':memory:')\ndb.execute('CREATE TABLE doc (id TEXT, version INTEGER, body TEXT)')\ndb.execute(\"INSERT INTO doc VALUES ('d1', 3, 'original')\")\n\ndef patch(doc_id, expected_version, fields):\n    # The version check lives in the write, not in the earlier read.\n    assignments = ', '.join(f'{k}=?' for k in fields)\n    cur = db.execute(\n        f'UPDATE doc SET {assignments}, version=version+1 WHERE id=? AND version=?',\n        (*fields.values(), doc_id, expected_version))\n    if cur.rowcount == 0:\n        current = db.execute('SELECT version, body FROM doc WHERE id=?', (doc_id,)).fetchone()\n        # 409/412 carries the current state so the client's edit is not lost.\n        return 409, {'currentVersion': current[0], 'currentBody': current[1]}\n    return 200, {'version': expected_version + 1}\n\nprint(patch('d1', 3, {'body': 'Alice edit'}))\nprint(patch('d1', 3, {'body': 'Bob edit'}))       # Bob read version 3 too\nprint(patch('d1', 4, {'body': 'Bob rebased'}))\n\n# Little's Law: L = arrival rate x time in system.\nrate_per_sec, latency_sec = 120.0, 0.25\nprint('in-flight work:', rate_per_sec * latency_sec)"]],
        "pitfalls": [
            "Check-then-act in two statements → the overwrite becomes wrong between read and write.",
            "Whole-object PUT → fields the sender never saw are erased.",
            "Bare 409 → the client's unsaved edit is discarded instead of merged.",
            "Lock without expiry → the next writer waits on a dead owner.",
            "Pool size by intuition → the system is either starved or flooded.",
        ],
        "verify": [
            "The version comparison happens inside the write statement.",
            "Patches carry only changed fields.",
            "Conflicts return current state for client-side merge.",
            "Every lock has an expiry or fencing token.",
            "Concurrency limits are derived from measured rate and latency.",
        ],
        "sources": ["mdn-if-match", "mdn-409", "kleppmann-locking"],
    },
    {
        "id": "errors/error-contract",
        "component": "Errors",
        "title": "Stable error codes and quotable ids",
        "description": "Problem details with a stable type URI, status matching the body, per-occurrence instance and a correlation id the user can quote.",
        "when": ["a client parses message prose to branch", "the framework returns HTML for a failed API call", "a user reports a failure with nothing to quote"],
        "do": [
            "Give each problem class a stable URI type and keep its title identical everywhere.",
            "Repeat the status in the body and keep it equal to the status line.",
            "Design the error body as deliberately as the success body.",
            "Return a request or trace identifier on failures and show it where users report problems.",
        ],
        "code": [["python", "import json\nimport uuid\n\nTYPES = {\n    'validation': ('https://api.example.com/problems/validation', 'Validation failed', 422),\n    'quota': ('https://api.example.com/problems/quota-exceeded', 'Quota exceeded', 429),\n}\n\ndef problem(kind, detail, trace_id=None):\n    type_uri, title, status = TYPES[kind]\n    trace_id = trace_id or uuid.uuid4().hex[:16]\n    body = {\n        'type': type_uri,                 # clients branch on this, never on prose\n        'title': title,                   # identical for every occurrence of the class\n        'status': status,                 # agrees with the HTTP status line\n        'detail': detail,                 # free prose for humans, safe to rewrite\n        'instance': f'/requests/{trace_id}',\n        'traceId': trace_id,              # printable on the error screen and searchable\n    }\n    return status, {'Content-Type': 'application/problem+json'}, json.dumps(body)\n\nstatus, headers, payload = problem('validation', 'email is not a valid address')\nprint(status, headers['Content-Type'])\nprint(payload)"]],
        "pitfalls": [
            "Branching on message text → the next copy edit breaks the client.",
            "Status 200 with an error body → intermediaries treat the failure as success.",
            "Framework HTML or stack trace → the error contract is an accident of the framework.",
            "No correlation id → support cannot turn the user's report into a lookup.",
        ],
        "verify": [
            "Each problem class has a stable type URI and an invariant title.",
            "Body status equals the status line.",
            "Error payloads have one documented shape everywhere.",
            "Every server failure carries an identifier the user can quote.",
        ],
        "sources": ["rfc9457", "w3c-trace-context"],
    },
    {
        "id": "file-transfers/signed-uploads",
        "component": "File Transfers",
        "title": "Sign uploads; verify bytes on confirmation",
        "description": "Private buckets, signed policies carrying size and type limits, magic-byte verification at confirmation, API keeps authorisation.",
        "when": ["uploads are proxied through the API and saturate it", "a signed URL is issued for a public bucket", "the declared content type is trusted"],
        "do": [
            "Keep the bucket private before treating any signed URL as authorisation.",
            "Put size and type constraints in the signed policy so storage refuses at the door.",
            "Let the API issue the constrained signature while the bytes go straight to storage.",
            "Verify magic bytes and checksum at confirmation, when the bytes exist.",
        ],
        "code": [["python", "import hashlib\n\nMAGICS = {b'\\x89PNG\\r\\n\\x1a\\n': 'image/png', b'%PDF': 'application/pdf',\n          b'\\xff\\xd8\\xff': 'image/jpeg'}\n\ndef issue_policy(key, max_bytes):\n    # The API keeps authorisation; only the bytes bypass it.\n    return {'key': key, 'bucket': 'private-uploads',\n            'conditions': [['content-length-range', 1, max_bytes],\n                           ['starts-with', '$Content-Type', 'image/']]}\n\ndef confirm(key, declared_type, data, expected_checksum):\n    real_type = next((v for magic, v in MAGICS.items() if data.startswith(magic)), None)\n    if real_type is None:\n        return 422, 'unrecognised file signature'       # the header was only a claim\n    if real_type != declared_type:\n        return 422, f'declared {declared_type} but bytes are {real_type}'\n    if hashlib.sha256(data).hexdigest() != expected_checksum:\n        return 422, 'checksum mismatch'\n    return 200, {'key': key, 'type': real_type}\n\npolicy = issue_policy('avatars/u1.png', 2_000_000)\nprint(policy['conditions'][0])\npng = b'\\x89PNG\\r\\n\\x1a\\n' + b'payload'\nprint(confirm('avatars/u1.png', 'image/png', png, hashlib.sha256(png).hexdigest()))\nprint(confirm('avatars/u2.png', 'image/png', b'%PDF-1.7', 'x')[0])"]],
        "pitfalls": [
            "Public bucket with signed URLs → the object is reachable by key regardless of signature.",
            "Limit checked in application code → bandwidth and memory are already spent.",
            "Declared Content-Type trusted → the header describes what the client claims, not the bytes.",
            "Bytes bypass the API and so does authorisation → anyone can upload anything.",
        ],
        "verify": [
            "The store is private before signatures are treated as access control.",
            "Size and type limits live in the signed policy.",
            "The API signs; storage receives the bytes.",
            "Confirmation verifies magic bytes and checksum before the object is used.",
        ],
        "sources": ["aws-s3-presign", "gcs-policy-document", "owasp-file-upload"],
    },
    {
        "id": "filtering/allowlist-and-plan",
        "component": "Filtering",
        "title": "Allowlist filter fields, bind values and read the plan",
        "description": "Fixed filterable fields with bound parameters, an index per allowed filter, total ordering, unknown fields rejected with 400.",
        "when": ["a filter grammar accepts arbitrary columns", "a new filter makes the endpoint scan", "an unknown parameter silently returns everything"],
        "do": [
            "Fix the set of filterable fields and bind every value as a parameter.",
            "Pair each allowed filter with an index and read the query plan before shipping.",
            "Make the default sort total with a unique tiebreaker so pagination can resume.",
            "Reject unknown fields with a 400 that names the field.",
        ],
        "code": [["python", "import sqlite3\n\nALLOWED = {'status': 'status', 'region': 'region'}     # the exposed grammar is this set\n\ndef build_query(params):\n    unknown = set(params) - set(ALLOWED) - {'sort'}\n    if unknown:\n        return 400, f\"unknown filter field: {sorted(unknown)[0]}\"\n    where = ' AND '.join(f'{ALLOWED[k]}=?' for k in params if k in ALLOWED)\n    sql = 'SELECT id, status, region FROM reports'\n    if where:\n        sql += f' WHERE {where}'\n    sql += ' ORDER BY created_at, id'                  # total order: ties end at the unique key\n    return 200, (sql, [v for k, v in params.items() if k in ALLOWED])\n\ndb = sqlite3.connect(':memory:')\ndb.execute('CREATE TABLE reports (id TEXT, status TEXT, region TEXT, created_at TEXT)')\ndb.execute('CREATE INDEX idx_reports_status ON reports (status, created_at, id)')\nprint(build_query({'status': 'open', 'bogus': 'x'})[0])\nstatus, (sql, values) = build_query({'status': 'open'})\nprint(sql, values)\nplan = db.execute('EXPLAIN QUERY PLAN ' + sql, values).fetchall()\nprint([row[-1] for row in plan])                        # read the plan, not just the SQL"]],
        "pitfalls": [
            "Client-named columns → injection surface plus an unbounded scan.",
            "Filter without an index → the grammar expresses what the database cannot answer.",
            "Sort with ties → the cursor has no unique place to resume and pages disagree.",
            "Unknown field ignored → the whole collection looks like a valid answer.",
        ],
        "verify": [
            "Only allowlisted fields reach the query and every value is bound.",
            "Each allowed filter has a supporting index whose plan was read.",
            "The default sort ends with a unique key.",
            "Unknown fields are rejected with a 400 naming the field.",
        ],
        "sources": ["owasp-sqli", "pg-explain"],
    },
    {
        "id": "http-caching/keys-and-validators",
        "component": "HTTP Caching",
        "title": "Key caches on every input and revalidate with validators",
        "description": "Vary declared for representation-changing headers, ETag with 304, private for caller-derived responses, versioned URLs instead of purges.",
        "when": ["a cache serves the wrong language or encoding", "every conditional request downloads the body again", "a purge leaves stale entries behind"],
        "do": [
            "Declare every header that changes the representation in Vary and audit the key.",
            "Emit a strong ETag and honour If-None-Match with 304 and no body.",
            "Mark caller-derived responses private before any shared cache sees them.",
            "Version cache keys in the URL and let old entries expire instead of racing purges.",
        ],
        "code": [["python", "import hashlib\n\ndef response(request_headers, body, personalised=False):\n    etag = '\"' + hashlib.sha256(body.encode()).hexdigest()[:16] + '\"'\n    headers = {\n        'ETag': etag,\n        'Vary': 'Accept-Language',                     # the body depends on this header\n        'Cache-Control': 'private, max-age=60' if personalised else 'public, max-age=300',\n    }\n    if request_headers.get('If-None-Match') == etag:\n        return 304, headers, b''                       # a few bytes instead of the body\n    return 200, headers, body.encode()\n\nbody = 'Bonjour, rapport hebdomadaire'\nstatus, headers, payload = response({'Accept-Language': 'fr'}, body)\nprint(status, headers['ETag'], headers['Cache-Control'])\nstatus2, _, payload2 = response({'If-None-Match': headers['ETag']}, body)\nprint(status2, len(payload2), 'bytes')\n# Asset URLs carry the build: /assets/app-2026-12-15.js — old entries expire unpurged."]],
        "pitfalls": [
            "Vary missing → the wrong representation is served under the right URL.",
            "No validator → every freshness check costs a full body.",
            "Caller-derived response marked public → one user's answer is handed to the next.",
            "Purge as a correctness mechanism → in-flight requests already hold the old key.",
        ],
        "verify": [
            "Every representation-changing input is in the cache key or Vary.",
            "If-None-Match with the current ETag returns 304 with no body.",
            "Personalised responses carry private.",
            "New content gets a new URL instead of a purge.",
        ],
        "sources": ["mdn-vary", "mdn-if-none-match", "rfc9111"],
    },
    {
        "id": "idempotency/keys-and-results",
        "component": "Idempotency",
        "title": "One key, one stored result, shared across instances",
        "description": "Payload fingerprints on keys, atomic shared key store, stored status and body, 409 while in flight, retry resolves to the original result.",
        "when": ["a client retries after a lost response", "a key is reused with a different payload", "two instances process the same retry"],
        "do": [
            "Make the key the identity of the attempt because the client cannot know whether the first landed.",
            "Store keys in storage every instance reaches and claim them atomically.",
            "Fingerprint the payload and reject a mismatch as a client bug.",
            "Store status and body on completion and return 409 while the attempt is in flight.",
        ],
        "code": [["python", "import hashlib\nimport sqlite3\n\ndb = sqlite3.connect(':memory:')\ndb.execute('CREATE TABLE idem (key TEXT PRIMARY KEY, fingerprint TEXT, status INTEGER, body TEXT)')\n\ndef create_charge(key, payload):\n    fingerprint = hashlib.sha256(repr(sorted(payload.items())).encode()).hexdigest()\n    row = db.execute('SELECT fingerprint, status, body FROM idem WHERE key=?', (key,)).fetchone()\n    if row:\n        if row[0] != fingerprint:\n            return 422, 'key reused with a different payload'   # a client bug, not a new request\n        if row[1] is None:\n            return 409, 'original request still in flight'\n        return row[1], row[2]                              # the stored original result\n    try:\n        db.execute('INSERT INTO idem VALUES (?,?,NULL,NULL)', (key, fingerprint))  # atomic claim\n    except sqlite3.IntegrityError:\n        return 409, 'original request still in flight'\n    result = (201, f\"charged {payload['amount']} {payload['currency']}\")\n    db.execute('UPDATE idem SET status=?, body=? WHERE key=?', (result[0], result[1], key))\n    return result\n\nprint(create_charge('key-1', {'amount': 500, 'currency': 'EUR'}))\nprint(create_charge('key-1', {'amount': 500, 'currency': 'EUR'}))   # retry: same stored result\nprint(create_charge('key-1', {'amount': 900, 'currency': 'EUR'}))   # changed body: rejected"]],
        "pitfalls": [
            "Key in process memory → the instance receiving the retry cannot see it.",
            "Changed payload accepted under one key → the corrupted caller is hidden.",
            "Recomputing the result on retry → a duplicate execution, not a replay.",
            "No in-flight state → the retry arriving mid-execution runs a second charge.",
        ],
        "verify": [
            "A retry returns the original stored status and body.",
            "Key claims are atomic in storage shared by all instances.",
            "A fingerprint mismatch is rejected as a client bug.",
            "An in-flight attempt answers 409 rather than executing twice.",
        ],
        "sources": ["stripe-idempotency", "rfc9110"],
    },
    {
        "id": "observability/labels-and-traces",
        "component": "Observability",
        "title": "Budget labels, propagate ids, sample after the outcome",
        "description": "Bounded label values only, traceparent forwarded on every hop, alerts on user symptoms, tail sampling that keeps errors and slow traces.",
        "when": ["metrics costs grow with traffic", "a trace stops at the first service boundary", "a one-percent sample contains no failures"],
        "do": [
            "Budget labels to small bounded sets and move per-request ids into logs and traces.",
            "Propagate traceparent on every outbound call and return the trace id to the client.",
            "Alert on user-facing symptoms such as error rate and p99, and use causes to diagnose.",
            "Decide sampling after the outcome and keep every error and slow trace.",
        ],
        "code": [["python", "import random\n\nALLOWED_LABELS = {'method': 20, 'status_class': 5, 'route_template': 40}\n\ndef observe(route_template, method, status, latency_ms, trace):\n    if route_template.count('/') > 4 or '{id}' not in route_template:\n        raise ValueError('unbounded label value')      # a raw id would mint a series per request\n    labels = {'method': method, 'status_class': status // 100, 'route': route_template}\n    trace.setdefault('hops', []).append('api')          # traceparent survives every hop\n    keep = status >= 500 or latency_ms > 1000 or random.random() < 0.01\n    return labels, keep                               # the decision is made after the outcome\n\nprint(observe('/reports/{id}', 'GET', 200, 80, {})[0])\nprint(observe('/reports/{id}', 'GET', 500, 120, {})[1])   # every error is kept\ntry:\n    observe('/reports/12345', 'GET', 200, 80, {})\nexcept ValueError as e:\n    print('rejected:', e)"]],
        "pitfalls": [
            "user_id or request_id as a label → a series per user, cost grows with traffic.",
            "traceparent dropped at a hop → downstream work is invisible to the edge.",
            "Paging on CPU → a cause that is often normal, while the user's symptom burns.",
            "Head sampling at one percent → failures discarded at the same rate as successes.",
        ],
        "verify": [
            "Every metric label has a bounded, budgeted value set.",
            "The trace identifier survives every hop and reaches the client.",
            "Pages fire on symptoms; causes live on dashboards.",
            "Sampling keeps all errors and slow traces, decided after the outcome.",
        ],
        "sources": ["prometheus-instrumentation", "w3c-trace-context", "otel-tail-sampling"],
    },
    {
        "id": "pagination/total-order-cursors",
        "component": "Pagination",
        "title": "Seek with cursors over a total order",
        "description": "Last sort key encoded in an opaque token, unique tiebreaker appended, end-of-collection explicit, collections bounded from the first release.",
        "when": ["rows repeat or vanish between pages", "a client decodes the cursor token", "an old unbounded collection must be paginated"],
        "do": [
            "Encode the last sort key in the token and seek from it instead of skipping rows.",
            "Append the primary key to the sort so ties have a unique place to resume.",
            "Keep the token opaque and make end-of-collection an explicit empty token.",
            "Bound every collection from the first release; adding pagination later breaks clients.",
        ],
        "code": [["python", "import base64\nimport json\n\nROWS = [{'created_at': '2026-12-01', 'id': 'r1'}, {'created_at': '2026-12-01', 'id': 'r2'},\n        {'created_at': '2026-12-02', 'id': 'r3'}, {'created_at': '2026-12-03', 'id': 'r4'}]\n\ndef page(rows, cursor=None, size=2):\n    after = json.loads(base64.urlsafe_b64decode(cursor)) if cursor else None\n    ordered = sorted(rows, key=lambda r: (r['created_at'], r['id']))   # total order\n    if after:\n        ordered = [r for r in ordered if (r['created_at'], r['id']) > (after['created_at'], after['id'])]\n    items = ordered[:size]\n    next_cursor = None\n    if len(ordered) > size:\n        last = items[-1]\n        next_cursor = base64.urlsafe_b64encode(\n            json.dumps({'created_at': last['created_at'], 'id': last['id']}).encode()).decode()\n    return items, next_cursor or ''                       # empty token means end of collection\n\nitems, cursor = page(ROWS)\nprint([r['id'] for r in items], 'next:', bool(cursor))\nROWS.insert(0, {'created_at': '2026-12-01', 'id': 'r0'})  # inserted mid-read: no drift\nitems2, cursor2 = page(ROWS, cursor)\nprint([r['id'] for r in items2], 'next:', bool(cursor2))"]],
        "pitfalls": [
            "Offset over a changing collection → rows inserted mid-read shift every later page.",
            "Non-unique sort → rows sharing the sort value jump or vanish between pages.",
            "Client decoding base64 → the token has coupled the client to the storage layout.",
            "Pagination added later → existing clients receive a truncated collection with no advance path.",
        ],
        "verify": [
            "The cursor encodes the last sort key and seeks rather than offsets.",
            "The sort ends with the unique primary key.",
            "Tokens are opaque and end-of-collection is an explicit empty token.",
            "Every collection has been bounded since its first release.",
        ],
        "sources": ["stripe-pagination", "pg-explain"],
    },
    {
        "id": "rate-limiting/shared-counters",
        "component": "Rate Limiting",
        "title": "Price the work, share the counters, name the retry window",
        "description": "Cost-weighted limits keyed by tenant, atomic shared counters, Retry-After and quota headers, windows fitted to traffic shape.",
        "when": ["a cheap endpoint and a costly search share one limit", "ten replicas each allow the full rate", "a refused client retries in a tight loop"],
        "do": [
            "Price each endpoint by its real cost and key the limit on the consuming tenant.",
            "Keep counters in shared state with an atomic increment across all instances.",
            "Return Retry-After and the quota headers with every refusal.",
            "Choose the algorithm and window per workload and document a separate batch path.",
        ],
        "code": [["python", "import time\n\nCOSTS = {'/reports/{id}': 1, '/search': 20}        # a request is not a unit of work\nBUCKET = {'tokens': 100.0, 'updated': time.monotonic()}   # shared store in production\nCAPACITY, REFILL_PER_SEC = 100.0, 5.0\n\ndef allow(tenant, route, now=time.monotonic()):\n    elapsed = now - BUCKET['updated']\n    BUCKET['tokens'] = min(CAPACITY, BUCKET['tokens'] + elapsed * REFILL_PER_SEC)\n    BUCKET['updated'] = now\n    cost = COSTS[route]\n    if BUCKET['tokens'] >= cost:\n        BUCKET['tokens'] -= cost\n        return 200, {'RateLimit-Remaining': int(BUCKET['tokens'])}\n    wait = (cost - BUCKET['tokens']) / REFILL_PER_SEC\n    return 429, {'Retry-After': max(1, round(wait))}   # a when, not just a no\n\nprint(allow('tenant-a', '/search'))\nprint(allow('tenant-a', '/search'))\nfor _ in range(3):\n    print(allow('tenant-a', '/reports/{id}'))\nprint(allow('tenant-b', '/search', now=time.monotonic() + 30))\nBUCKET['tokens'], BUCKET['updated'] = 5.0, time.monotonic()\nprint(allow('tenant-c', '/search'))          # refused, with a named retry window"]],
        "pitfalls": [
            "Flat request count → a search and a lookup cost the same on paper only.",
            "Per-process counter → ten instances allow ten times the configured rate.",
            "429 without Retry-After → the client retries immediately and worsens the overload.",
            "One window for everyone → interactive bursts and batch jobs need different shapes.",
        ],
        "verify": [
            "Limits are priced per endpoint cost and keyed by tenant.",
            "Counters are shared and atomic across every instance.",
            "Every refusal carries Retry-After and quota headers.",
            "Each traffic class has a documented algorithm, window and batch path.",
        ],
        "sources": ["mdn-retry-after", "rfc6585", "ratelimit-headers"],
    },
    {
        "id": "resilience/deadlines-and-jitter",
        "component": "Resilience",
        "title": "Deadline every hop, retry once with jitter, break on long outages",
        "description": "Timeouts shrinking inward, retries at one layer only, full jitter, a breaker that fails fast and probes.",
        "when": ["a dependency hangs and callers pile up", "client, gateway and service all retry", "a recovering service is hit by a synchronised wave"],
        "do": [
            "Give every hop a timeout and make the budget shrink inward.",
            "Retry at one layer and make the operation safe to repeat.",
            "Add jitter so clients that failed together do not return together.",
            "Open a breaker on sustained failure to fail fast, and probe for recovery.",
        ],
        "code": [["python", "import random\nimport time\n\nBUDGET_SEC = 2.0\n\ndef call_with_resilience(operation, attempts=3):\n    deadline = time.monotonic() + BUDGET_SEC       # the outer budget bounds every hop\n    for attempt in range(attempts):                # retries live at this one layer only\n        remaining = deadline - time.monotonic()\n        if remaining <= 0:\n            return 503, 'deadline exceeded'\n        try:\n            return operation(timeout=remaining)    # the budget shrinks inward\n        except TransientError:\n            backoff = min(1.0, 0.05 * 2 ** attempt)\n            time.sleep(random.uniform(0, backoff)) # full jitter spreads the wave\n    return 503, 'still failing; breaker opens after sustained failures'\n\nclass TransientError(Exception):\n    pass\n\nattempts = {'n': 0}\ndef flaky(timeout):\n    attempts['n'] += 1\n    if attempts['n'] < 3:\n        raise TransientError()\n    return 200, 'ok'\n\nprint(call_with_resilience(flaky))"]],
        "pitfalls": [
            "No deadline → the caller waits for the slowest possible failure.",
            "Retries at every layer → one request becomes three cubed.",
            "Identical backoff schedules → recovering service is hit by one wave.",
            "Retrying through an hour-long outage → amplified load with no prospect of success.",
        ],
        "verify": [
            "Every hop has a timeout and budgets shrink inward.",
            "Exactly one layer retries, over an operation safe to repeat.",
            "Backoff includes jitter, not just multiplication.",
            "A breaker fails fast during sustained outages and probes recovery.",
        ],
        "sources": ["aws-builders-backoff", "fowler-circuit-breaker"],
    },
    {
        "id": "resources/nouns-and-transitions",
        "component": "Resources",
        "title": "Name plural nouns, keep ids opaque, expose ruled transitions",
        "description": "Predictable plural lowercase resource names, one level of containment, opaque string ids, custom methods for state changes with rules.",
        "when": ["a new endpoint needs a URL", "a client computes the next id by adding one", "voiding an invoice is a field on the update form"],
        "do": [
            "Name the thing, keep it plural and lowercase, and let the method carry the verb.",
            "Nest one level only and promote anything deeper to a top-level resource.",
            "Keep identifiers opaque strings in the path regardless of storage type.",
            "Expose ruled transitions as explicit action endpoints such as /invoices/{id}:void.",
        ],
        "code": [["python", "ROUTES = {\n    'list': ('GET', '/reports'),\n    'get': ('GET', '/reports/{report_id}'),\n    'lines': ('GET', '/reports/{report_id}/lines'),        # one level of containment\n    'void': ('POST', '/invoices/{invoice_id}:void'),        # a ruled transition is an action\n}\n\ndef void_invoice(invoice, reason):\n    if invoice['status'] != 'issued':\n        return 409, {'type': '/problems/invalid-transition',\n                     'detail': f\"cannot void from {invoice['status']}\"}\n    invoice['status'] = 'voided'                            # the rule lives in the operation\n    invoice['voidReason'] = reason\n    return 200, invoice\n\ninvoice = {'id': 'inv_8f3k2a', 'status': 'issued'}          # opaque string, never arithmetic\nprint(void_invoice(invoice, 'issued in error')[1]['status'])\nprint(void_invoice({'id': 'inv_9', 'status': 'draft'}, 'x')[0])\nprint(ROUTES['void'])"]],
        "pitfalls": [
            "Verbs in the path for ordinary CRUD → every endpoint invents its own convention.",
            "Three-level nesting → containment used as a query language.",
            "Integer ids → clients do arithmetic and assume the next one exists.",
            "Void as a status field on PATCH → the transition's rules are whatever the form sends.",
        ],
        "verify": [
            "Resource names are plural, lowercase nouns and methods carry the verbs.",
            "Nesting is one level; deeper children are top-level resources.",
            "Identifiers are opaque strings in the path.",
            "Each ruled transition has an explicit action endpoint.",
        ],
        "sources": ["gcp-naming", "gcp-custom-methods", "gcp-resources"],
    },
    {
        "id": "status-codes/next-question",
        "component": "Status Codes",
        "title": "Choose codes for intermediaries and the client's next step",
        "description": "404 to avoid existence disclosure, codes intermediaries can act on, retry-versus-fix semantics, per-item outcomes for batches.",
        "when": ["a forbidden resource is confirmed to exist", "a cache stores an error as success", "a batch half succeeds"],
        "do": [
            "Use 404 where the caller is not entitled to know the resource exists.",
            "Choose the code for what caches, proxies and retries must do, then let the body explain.",
            "Answer the client's next question: retry, fix the request or authenticate.",
            "Return 200 with per-item results when one request has more than one outcome.",
        ],
        "code": [["python", "def read_report(caller, report):\n    if report is None:\n        return 404, {'title': 'Not found'}\n    if not report['shared_with'].__contains__(caller):\n        return 404, {'title': 'Not found'}      # 403 would confirm the report exists\n    return 200, report\n\ndef batch(items):\n    results = []\n    for item in items:\n        if 'amount' not in item:\n            results.append({'id': item['id'], 'status': 422, 'error': 'amount required'})\n        else:\n            results.append({'id': item['id'], 'status': 201})\n    # No single status is honest about both halves: 200 with per-item outcomes.\n    return 200, {'results': results}\n\nprint(read_report('mallory', {'id': 'r9', 'shared_with': ['alice']})[0])\nprint(batch([{'id': 'a', 'amount': 10}, {'id': 'b'}]))\n# 503 + Retry-After tells intermediaries and clients to retry later; 422 says fix the request."]],
        "pitfalls": [
            "403 where 404 would do → the caller learns the resource exists.",
            "200 with an error body → caches and retries treat failure as success.",
            "Code describing internal state → the client cannot tell retry from fix.",
            "One status for a half-succeeded batch → one half of the truth is lost.",
        ],
        "verify": [
            "Unentitled callers get absence rather than confirmation.",
            "Every code is chosen for intermediary behaviour first.",
            "Each error makes the client's next step unambiguous.",
            "Batches return per-item outcomes.",
        ],
        "sources": ["mdn-403", "rfc9110", "mdn-207"],
    },
    {
        "id": "versioning/deprecate-with-a-date",
        "component": "Versioning",
        "title": "Change compatibly, deprecate with a date, watch old traffic",
        "description": "Additive changes until a new major version, Deprecation plus Sunset and successor link, old contract serving until traffic reaches zero, changelog at the contract home.",
        "when": ["a field must be removed or renamed", "an old API version is scheduled for retirement", "installed clients cannot be force-upgraded"],
        "do": [
            "Add rather than remove, and reserve breaking changes for a new major version.",
            "Pair Deprecation with Sunset and a successor-version link.",
            "Publish changes where the contract itself is advertised, not only in a blog post.",
            "Keep the old contract serving until its measured traffic actually reaches zero.",
        ],
        "code": [["python", "from datetime import date\n\nDEPRECATION = date(2026, 12, 15)\nSUNSET = date(2027, 6, 15)\n\ndef v1_response(payload, traffic_today):\n    headers = {\n        'Deprecation': f'@{int(DEPRECATION.strftime(\"%s\"))}',\n        'Sunset': SUNSET.strftime('%a, %d %b %Y 00:00:00 GMT'),\n        'Link': '</v2/reports>; rel=\"successor-version\"',\n        'X-Change-Log': 'https://api.example.com/changelog#v1-deprecation',\n    }\n    if traffic_today > 0:\n        return 200, headers, payload          # still serving: installed clients cannot be forced\n    return 410, headers, {'title': 'Gone', 'detail': 'v1 sunset; use the successor link'}\n\nstatus, headers, _ = v1_response({'reports': []}, traffic_today=42)\nprint(status, headers['Sunset'], headers['Link'])\nprint(v1_response({}, traffic_today=0)[0])\n# Compatible change: add report.summary. Breaking change (rename report.title) waits for v2."]],
        "pitfalls": [
            "Field renamed in place → binaries compiled against the old contract break silently.",
            "Deprecation without Sunset → clients cannot plan a migration.",
            "Changelog only in a blog post → the developer debugging a failure never sees it.",
            "Retirement by calendar alone → installed clients still calling are abandoned.",
        ],
        "verify": [
            "Changes within a major version are additive only.",
            "Every deprecation carries a sunset date and a successor link.",
            "The changelog lives at the contract's own home.",
            "Retirement waits for measured traffic to reach zero.",
        ],
        "sources": ["rfc9745", "rfc8594", "semver"],
    },
]

# Budget trims: v3 why/do text shortened where the law line exceeded 140 tokens.
_TRIMS = {
    "Backpressure": {
        "why": "An unbounded buffer converts a producer-consumer rate mismatch into memory pressure and then collapse.",
        "do": "Bound every queue edge, propagate consumer demand and decide the shed policy before the flood.",
    },
    "Little's Law": {
        "why": "L = rate x time-in-system holds regardless of arrival or service distributions, so concurrency is a measured product, not a dial.",
        "do": "Size concurrency limits from measured throughput times latency.",
    },
    "Delivery Semantics": {
        "break": "A naturally idempotent handler, such as a set-to-value write, may skip dedupe; assuming exactly-once from the broker is the defect.",
    },
    "Bypass Pattern": {
        "why": "Moving bytes straight to storage removes the bandwidth cost, but who may upload what still belongs to the service.",
        "break": "Small uploads may be proxied through the API; bypassing authorisation or confirmation along with the bytes is the defect.",
    },
}
for _name, _trim in _TRIMS.items():
    OVERRIDES.setdefault(_name, {}).update(_trim)
