---
type: component
domain: ai-engineering
---

# Agent Tracing

## Principles (4)

- [Latency](Principles/Latency.md)
- [Store](Principles/Store.md)
- [Uniform](Principles/Uniform.md)
- [Wrong](Principles/Wrong.md)

## Knowledge

### Standards

- [OpenTelemetry — GenAI semantic conventions](Knowledge/Standards/otel-genai-semconv.md)

### Practitioner

- [Anthropic Engineering](Knowledge/Practitioner/anthropic-eng.md)
- [Eugene Yan](Knowledge/Practitioner/eugeneyan.md)

## Where this bends

The trace store becomes a second copy of every prompt, so redaction is a retention obligation and not a nicety.

→ [Anthropic Engineering](Knowledge/Practitioner/anthropic-eng.md), [Eugene Yan](Knowledge/Practitioner/eugeneyan.md)
