---
type: principle
priority: consult
---

# Default

**The default answer is the average answer, and the average answer is not shipped.**

The first answer that comes to mind is the average of everything already made in this craft, and it feels right because it is familiar. Name that default in one line before acting. Then name its well-known opposite: that is the second answer, and it is a default too. Refuse both unless the case truly asks for one, and move instead to a third answer that comes from a fact of this case — its project, audience, constraints or odd details. A choice that could only belong here is the goal; a choice that could belong anywhere is the default wearing new clothes. Do not swap one cliche for its opposite, and do not treat the escape as a habit: if the move you are making is the move you made last time, it is a default now. This loop governs only choices left open. Where no choice is open, or the user asked for the plain standard version, it passes silently. In this domain the loop is consulted at judgement points, above the floors named in the table below. The principles are divided between floors, which are never traded away, and guidance, which describes the standard treatment. Where a choice is genuinely open, name the default in one line, check it against the facts of this case, and move only where a case reason says to; concluding that the standard choice is right is a valid outcome when the reason is this case's, stated in one sentence.

## The default here

| Component | The default | The floor |
|---|---|---|
| [Async Delivery](Async Delivery/Async Delivery.md) | The standard treatment (Dead Letter: A dead letter is a decision deferred to a named owner.) — until the bend: The consumer must run exactly once — at-least-once delivery plus a non-idempotent handler is a duplicate every time. | The component's floors; its bend states where the standard gives |
| [Concurrency Control](Concurrency Control/Concurrency Control.md) | The standard treatment (Conflict Response: A conflict response without current state is a conflict that loses the edit.) — until the bend: The client sends the whole object back — field-level merging is then impossible and the conflict is unresolvable. | The component's floors; its bend states where the standard gives |
| [Errors](Errors/Errors.md) | The standard treatment (Path: An error at depth needs a path, not a message.) — until the bend: The failure is on a nested field — a flat error shape loses the path and the client cannot highlight the input. | The component's floors; its bend states where the standard gives |
| [File Transfers](File Transfers/File Transfers.md) | The standard treatment (Bypass: Bytes should not pass through the process that authorises them.) — until the bend: The bucket is public — the signed URL is then a convenience, not a control. | The component's floors; its bend states where the standard gives |
| [Filtering](Filtering/Filtering.md) | The standard treatment (Allowlisting: Allowlisting is what makes the grammar safe to expose.) — until the bend: The filter is on a computed value — no index serves it, and the plan is a scan however the grammar is written. | The component's floors; its bend states where the standard gives |
| [HTTP Caching](HTTP Caching/HTTP Caching.md) | The standard treatment (Cache Key: A cache key must contain every input the response depends on.) — until the bend: The response depends on the user — public caches it once and serves it to everyone. | The component's floors; its bend states where the standard gives |
| [Idempotency](Idempotency/Idempotency.md) | The standard treatment (Key Reuse: A key reused with a different body is a client bug, not a new request.) — until the bend: The key is stored per process — a retry to another instance is a second charge. | The component's floors; its bend states where the standard gives |
| [Observability](Observability/Observability.md) | The standard treatment (Cardinality: Cardinality is decided by the label you choose.) — until the bend: The trace is sampled before the error — the failing request is the one that was dropped. | The component's floors; its bend states where the standard gives |
| [Pagination](Pagination/Pagination.md) | The standard treatment (Cursor: A cursor is a position in an ordering, not an offset.) — until the bend: The sort key is not unique — cursors then skip or repeat rows silently. | The component's floors; its bend states where the standard gives |
| [Rate Limiting](Rate Limiting/Rate Limiting.md) | The standard treatment (Limited Unit: The unit being limited should match the cost being controlled.) — until the bend: The client is a legitimate batch job — a per-second limit turns an hour of work into a day. | The component's floors; its bend states where the standard gives |
| [Resilience](Resilience/Resilience.md) | The standard treatment (Backoff: Backoff assumes the outage ends soon.) — until the bend: The dependency is down for an hour — backoff still amplifies, and only the breaker helps. | The component's floors; its bend states where the standard gives |
| [Resources](Resources/Resources.md) | The standard treatment (Containment: Containment is a relationship, not a hierarchy to exploit.) — until the bend: The operation is not a resource — POST /approve is honest, and forcing it into CRUD hides the intent. | The component's floors; its bend states where the standard gives |
| [Status Codes](Status Codes/Status Codes.md) | The standard treatment (Existence Disclosure: A code that reveals existence is a privacy control.) — until the bend: The failure is partial — one code cannot describe a batch where half succeeded. | The component's floors; its bend states where the standard gives |
| [Versioning](Versioning/Versioning.md) | The standard treatment (Compatibility: Compatibility is decided by the change, not by the diff.) — until the bend: The client is a mobile app you cannot force-update — the old version lives for years and the deprecation date is unenforceable. | The component's floors; its bend states where the standard gives |

→ Consult this principle at every judgement point in this domain: name the default, check it against the floors below and the facts of this case, and keep or move from it for a stated case reason.

Stated by [Backend](SKILL.md).
