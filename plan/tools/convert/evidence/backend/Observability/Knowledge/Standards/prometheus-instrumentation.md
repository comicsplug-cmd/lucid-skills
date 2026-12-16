---
type: knowledge
kind: standard
url: https://prometheus.io/docs/practices/instrumentation/
---

# Prometheus: Instrumentation practices

Keep metric cardinality low; high-cardinality analysis belongs elsewhere.

<https://prometheus.io/docs/practices/instrumentation/>

## Locator

> As a general guideline, try to keep the cardinality of your metrics below 10, and for metrics that exceed that, aim to limit them to a handful across your whole system.
> — Prometheus Instrumentation: Things to watch out for

Cited by [Observability](../../Observability.md).
