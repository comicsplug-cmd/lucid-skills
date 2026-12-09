---
id: pooling
component: pooling
domain: database
summary: Size each pool from concurrency and hold time, and keep the sum of all pools under the server's limit.
load_when: The app fails under load with connection errors, or a pooler is being introduced — "too many clients already".
bends_when: the compute is serverless — every invocation wants a connection and no pool size survives that
sources: [pgbouncer, pg-docs, percona]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A connection is a scarce server process, not a client convenience.** Each backend consumes memory and contends for shared structures, so raising `max_connections` degrades every query. → Bound the total connections across every service.

**Pool size follows from work, not from safety margins.** Little's law — throughput times hold time — gives the connections actually needed; a large pool is a queue that hides the bottleneck. → Size from measured throughput and database time.

**The sum of pools is the number the server sees.** Ten pods at twenty connections consume a two-hundred-connection budget before any traffic arrives. → Add pods, workers, migrations and an operator into one budget.

**Held time matters more than checked-out time.** A connection idle in a transaction pins a snapshot and blocks vacuum for everyone else. → Time out idle transactions and release connections around slow external calls.

**Serverless breaks the assumption of a long-lived process.** Each invocation arrives with its own connection and no per-process pool survives to the next. → Put a shared pooler in front and treat its size as the real concurrency limit.

## What good looks like

Pool size follows from measured throughput and hold time, and the total across every service and replica stays below `max_connections` with room for migrations and operators. Waits are measured, not guessed at.

## How to

1. Size from Little's law: connections ≈ throughput × hold time. 200 requests per second at 5ms of database time is one connection's worth of work; the same rate at 50ms needs ten.
2. Add up every pool: pods × pool size, plus background workers, plus a margin for migrations and a human with `psql`. Ten pods at 20 connections exhausts a 200-connection server before traffic arrives.
3. Prefer small pools and more processes over large pools per process. A pool is a queue; a queue that is too long hides the bottleneck rather than removing it.
4. Put PgBouncer in transaction mode in front of short-query workloads. Session mode is required for session state, and it multiplies server connections back.
5. Account for what transaction mode breaks: session-level `SET`, `LISTEN`/`NOTIFY`, advisory locks held across statements, and prepared statements on older pooler versions.
6. Set `idle_in_transaction_session_timeout` and a statement timeout. A connection idling inside a transaction holds a snapshot and blocks vacuum.
7. Watch wait time, not utilisation. A pool at 100% with 2ms waits is healthy; one at 60% with 300ms waits is not.

## Worked example

```
API        8 pods × 10 = 80
workers    4 × 5       = 20
migrations + admin     = 10
                        ────
total                  = 110   vs max_connections = 200
```

PgBouncer then sits in front, so 110 client connections become about 25 server connections.

## Variations

- **Serverless** opens a connection per invocation; a pooler is mandatory, and `default_pool_size` becomes the real concurrency limit.
- **Read replicas** need their own pools — a single pool pointed at a replica list will not balance and will not fail over.
- **PgBouncer versus an application pool**: the application pool bounds concurrency per process, the pooler bounds it per server. Most systems want both.
- **Long analytical queries** hold a connection for seconds; they belong on a separate pool and usually a separate replica.

## Where this bends

Assumes a long-lived process. On serverless compute every invocation wants a connection, and no pool size survives that. `pgbouncer`

## Signals you got it wrong

- `max_connections` raised to 1000 because the app kept running out — each connection is a process and the context switching makes it worse.
- Pool size set to 50 "for safety" in every pod.
- Connections idle in transaction for minutes, and autovacuum falling behind.
- A pooler in session mode in front of a stateless HTTP API.
- Connection errors only at deploy time, when the old and new pods overlap.
