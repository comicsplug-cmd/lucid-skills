---
type: knowledge
kind: example
url: https://eugeneyan.com
---

# Worked example: parse, validate, repair

A structured-output call has four failure points, and only the first is the
schema's job. Handle them in order:

```python
raw, finish = call(model, schema=SMALL_SCHEMA)

if finish == "refusal":          # a refusal is not malformed JSON
    return refusal(finish)

try:
    doc = json.loads(raw)        # 1. syntax
except json.JSONDecodeError:
    doc = repair(model, raw, SMALL_SCHEMA)

doc = coerce(doc, SMALL_SCHEMA)   # 2. shape: required, enums, types
if violations := validate(doc, SMALL_SCHEMA):
    doc = repair(model, doc, violations, SMALL_SCHEMA)  # one bounded retry

assert_business_rules(doc)        # 3. truth: the schema cannot know this
return write(doc)                # 4. only after 1-3 pass
```

Keep the schema small: required properties and enums, not a wide tree of
optionals. A wide schema spends tokens on every request and invites the model
to guess a field it does not know. Strict mode guarantees the shape, never the
truth, so business rules are checked after parsing and before the write.

<https://eugeneyan.com>

Cited by [Structured Output](../../Structured Output.md).
