---
id: observability
component: observability
domain: backend
summary: Make a failing request traceable from the client to the query.
load_when: Shipping an endpoint, or debugging one you cannot see inside — "something failed and I can't see why".
bends_when: the trace is sampled before the error — the failing request is the one that was dropped
sources: [otel-http, charity-wtf]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**A request is only traceable if its identifier survives every hop.** The edge that generated the id cannot see downstream work unless each service forwards it. → Propagate `traceparent` on every outbound call and return the id to the client.

**Cardinality is decided by the label you choose.** A raw path makes one series per invoice; a route template makes one per endpoint. → Use the route template as the dimension and keep the raw path on the span.

**A sample taken before the outcome cannot favour the interesting request.** At the edge the error has not happened yet, so a random one percent discards failures at the same rate as successes. → Decide after the outcome and keep every error and slow trace.

**Alerts should fire on what a user feels.** CPU is a cause and often normal, while error rate and p99 are the symptom that prompted the page. → Alert on symptoms and use causes for diagnosis.

## What good looks like

Given one failing request, you can name the service, the route, the status, and the slow dependency —
without adding a log line and redeploying.

## How to

1. Accept or generate a trace id at the edge, and return it to the client (a response header, and in the
   problem body — see `errors`) so a support ticket carries it.
2. Propagate it on every outbound call using W3C `traceparent`.
3. Emit one server span per request with the OpenTelemetry HTTP attributes: `http.request.method`,
   `url.path`, `http.response.status_code`, `server.address`.
4. Use the route template as the low-cardinality dimension. `/v1/invoices/{id}` aggregates;
   `/v1/invoices/inv_8f2c` creates one series per invoice and destroys the metrics.
5. Log one structured line per request: method, route, status, duration, trace id.
6. Alert on symptoms — error rate, p99 latency, saturation — rather than causes like CPU.

## Worked example

```
traceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01

span  GET /v1/invoices/{id}
  http.request.method       = GET
  url.path                  = /v1/invoices/inv_8f2c
  http.route                = /v1/invoices/{id}
  http.response.status_code = 200
  duration                  = 41ms
```

## Variations

- **Status of the conventions**: OpenTelemetry's HTTP semantic conventions are marked **Mixed**, not
  stable. Instrumentation migrating from v1.20.0 uses `OTEL_SEMCONV_STABILITY_OPT_IN` with `http` or
  `http/dup` to emit both old and new names during the transition. Check the current status before
  pinning attribute names into dashboards.
- **Metrics without traces** at very high volume: counters and histograms by route and status, traces
  sampled only on error or slow paths.
- **Logs only** for batch or CLI work where a span has no request to attach to.
- **Health checks** need no trace. Instrumenting them adds cost and no diagnostic value.

## Where this bends

Assumes the trace keeps the interesting request. Sampled before the error, the failing request is the one that was dropped. `otel-http`

## Signals you got it wrong

- `url.path` carrying raw ids — cardinality explosion, and the bill arrives before the diagnosis.
- A trace id in logs that is not propagated — the trace stops at the first service boundary.
- Alerts on CPU — the machine is busy, which is normal, and users may be fine.
- No route dimension — you know something is slow but not which endpoint.
- Dashboards pinned to attribute names that shifted during the semconv migration.
