---
id: structured-output
component: structured-output
domain: ai-engineering
summary: Parse against a schema, and know exactly what the schema does not guarantee.
load_when: You need JSON, a typed object, or a classification out of a model — "I need it to fill in a form".
bends_when: the schema admits a value the model cannot know — strict mode guarantees the shape, never the truth
sources: [openai-structured, json-schema, anthropic-tools, eugeneyan]
verified: 2026-12-06
recheck_by: 2027-03-06
---

## Principles

**Constrained decoding guarantees a shape, not a fact.** A required field can hold a plausible wrong value and still satisfy the schema. → Validate business rules after parsing and before the write.

**The schema's guarantee stops at the refusal.** A refusal, a truncation or an API error arrives outside the schema entirely. → Branch on finish reason and refusal before parsing.

**A wide schema spends tokens on every request and invites guesses.** Each optional field is a place the model can produce a confident wrong answer. → Keep the schema small with enums and required properties.

**A JSON-mode promise is syntactic only.** Valid JSON with no shape guarantee is a fallback, not the same contract. → Recognise which dialect is active and validate accordingly.

## What good looks like

The response is validated against a schema before anything reads it, invalid output is retried with the
validator's own error message, and refusals are handled rather than crashing.

## How to

1. Use schema-constrained decoding where the API has it: `strict: true` with a JSON Schema. The provider
   then constrains generation rather than asking politely for JSON.
2. Read the scope of that guarantee. Adherence holds for *completed, non-refusal* output. A refusal, a
   `max_tokens` truncation, or an API error still arrives outside the schema, so branch on the refusal
   field and the finish reason before parsing.
3. Satisfy the schema dialect's requirements for strict mode: every property in `required`, and
   `additionalProperties: false` at every level. A missing one silently downgrades you to JSON mode, which
   promises valid JSON and nothing about shape.
4. Validate business rules the schema cannot express — that an id exists, that a date is in the future —
   after parsing, and hand the failure back with the specific message for one retry.
5. Keep the schema small. Enums instead of free strings, no deeply nested optional objects. Every field is
   tokens on every request, and a wide schema invites a confident wrong answer in the extra space.
6. For tool calls, `strict: true` on the tool definition makes the arguments conform to `input_schema`.
   That is the difference between a handler that parses and one that guesses.

## Worked example

```python
r = client.responses.create(
    model="...",
    input=prompt,
    text={"format": {"type": "json_schema", "name": "invoice",
                     "strict": True, "schema": SCHEMA}})

if r.output[0].content[0].type == "refusal":      # not a schema error
    return Refused(r.output[0].content[0].refusal)
if r.status != "completed":                        # truncated at max_tokens
    return Incomplete(r.status)

obj = json.loads(r.output_text)                    # schema-conforming
validate_business_rules(obj)                       # the part the schema cannot do
```

## Variations

- **JSON mode** produces syntactically valid JSON with no shape guarantee. A fallback for models without
  structured outputs, not a substitute for one.
- **Two passes** — extract verbatim, then classify the extraction — when one schema would have to describe
  both reading and judgement.
- **Streaming** with partial JSON parsing for long objects, so the UI can render the first field before
  the last one exists.

## Where this bends

Assumes the schema is the contract. Strict mode guarantees the shape and says nothing about truth: a required
field with a plausible wrong value validates. Validation belongs before the write, not before the parse. `openai-structured`

## Signals you got it wrong

- A regex over model output, or a `json.loads` in `except` that retries the identical prompt.
- A field that is a string on Monday and a list on Tuesday.
- A refusal path that raises `KeyError` because the schema-shaped key was absent.
- `strict: true` set, and `additionalProperties` left at its default.
