---
type: component
domain: ai-engineering
---

# Structured Output

## Principles (4)

- [Constrained](Principles/Constrained.md)
- [Json-mode](Principles/Json-mode.md)
- [Schema's](Principles/Schema's.md)
- [Wide](Principles/Wide.md)

## Knowledge

### Standards

- [OpenAI Structured Outputs](Knowledge/Standards/openai-structured.md)
- [JSON Schema Draft 2020-12](Knowledge/Standards/json-schema.md)
- [Tool use with Claude](Knowledge/Standards/anthropic-tools.md)

### Practitioner

- [Eugene Yan](Knowledge/Practitioner/eugeneyan.md)


### Examples

- [Worked example: parse, validate, repair](Knowledge/Practitioner/example-worked-example-parse-validate-repair.md)

## Where this bends

The schema admits a value the model cannot know — strict mode guarantees the shape, never the truth.

→ [Eugene Yan](Knowledge/Practitioner/eugeneyan.md)

## Support

Strict JSON mode and constrained decoding are provider-specific: check that the
API you call supports them, and validate after parsing regardless. A refusal
arrives as a finish reason, not as malformed JSON.
