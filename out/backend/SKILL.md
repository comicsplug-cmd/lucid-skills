---
name: backend
lucid: domain
agent_created: true
description: |
  HTTP service contracts and the behaviour behind them: resources, status codes, pagination, filtering, caching, idempotency, concurrency control, rate limiting, resilience, async delivery, file transfer, versioning, errors and observability. MANDATORY: consult before designing or reviewing an endpoint, a queue consumer or the behaviour behind an API. Trigger immediately for: REST resource and URL design, 4xx/5xx and problem details, cursors and offsets, ETag/If-None-Match/Vary/Cache-Control, idempotency keys, optimistic locking and 409/412, 429 and Retry-After, timeouts, backoff, jitter and circuit breakers, at-least-once delivery, dead letters, transactional outbox, uploads and presigned URLs, deprecation and sunset, trace context, metrics cardinality and tail sampling. DO NOT trigger for: schema and query tuning (database), client-side data fetching (web), system-wide boundaries (architecture), deployment mechanics (devops).
---

backend | laws per component | guide lookup: lucid guide show backend/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Async Delivery: Backpressure, Dead Letter, Delivery Semantics, Dual Write, Per-Key Ordering
Concurrency Control: Lost Update, Little's Law, Conflict Response, Orphaned Lock, Request Shape
Errors: Stable Code, Status Line, Error Path, Ticket Reference
File Transfers: Declared Type, Early Limit, Private Store, Bypass Pattern
Filtering: Allowlisting, Filter Plan, Inherited Ordering, Rejected Filter
HTTP Caching: Cache Key, Validator, Shared Cache, Purge Race
Idempotency: Key Reuse, Shared Key Store, Stored Response, Unknown Attempt
Observability: Cardinality Budget, Surviving Identifier, User Signal, Late Sample
Pagination: Cursor, Tie Breaker, Opacity, Deferred Pagination
Rate Limiting: Limited Unit, Local Counter, Retry Window, Traffic Shape
Resilience: Backoff, Deadline, Retry Multiplication, Synchronised Wave
Resources: Containment, Opaque Identifier, Predictable URL, Ruled Transition
Status Codes: Existence Disclosure, Intermediary Rule, Next Question, Partial Outcomes
Versioning: Compatibility Rule, End Date, Invisible Client, Visible Changelog

GUIDES
async-delivery/pace-dedupe-park = Pace, dedupe and park queue messages
concurrency-control/version-check = Check the version in the write and bound every lock
errors/error-contract = Stable error codes and quotable ids
file-transfers/signed-uploads = Sign uploads; verify bytes on confirmation
filtering/allowlist-and-plan = Allowlist filter fields, bind values and read the plan
http-caching/keys-and-validators = Key caches on every input and revalidate with validators
idempotency/keys-and-results = One key, one stored result, shared across instances
observability/labels-and-traces = Budget labels, propagate ids, sample after the outcome
pagination/total-order-cursors = Seek with cursors over a total order
rate-limiting/shared-counters = Price the work, share the counters, name the retry window
resilience/deadlines-and-jitter = Deadline every hop, retry once with jitter, break on long outages
resources/nouns-and-transitions = Name plural nouns, keep ids opaque, expose ruled transitions
status-codes/next-question = Choose codes for intermediaries and the client's next step
versioning/deprecate-with-a-date = Change compatibly, deprecate with a date, watch old traffic

PAYLOADS
lucid laws backend/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show backend/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
