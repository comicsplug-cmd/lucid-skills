---
id: reference
component: reference
domain: technical-documentation
summary: Reference is a lookup table, so completeness beats prose and every entry looks the same.
load_when: Documenting an API, a CLI, a config file, or an error catalogue — "how do I document this API".
bends_when: the behaviour differs by version — a uniform entry hides the difference, and the version table has to live inside it
sources: [diataxis, google-style]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**Uniformity is what makes a lookup table scannable.** A reader knows where to look because every row answers the same questions in the same order; one entry that turns to prose breaks the scan for the whole table. → Hold one shape for every entry and answer the same fields in the same order.

**Incomplete reference is worse than none.** A reader who finds an authoritative-looking table stops consulting the source, so an omitted parameter becomes a silently wrong assumption rather than a question. → Cover every parameter, flag and error, and generate the list from the schema where possible.

**A version difference is information the entry must carry.** Where behaviour changed between releases, one uniform description hides the difference from exactly the reader who needs it, because they came to look up that field. → Put the version matrix inside the entry and say which version each row describes.

**An example the reader must go looking for is an example they will not use.** Lookup is a scan-and-stop activity, and a link to a separate examples page adds another decision at the moment the reader wanted an answer. → Put one complete example inline with each entry.

## What good looks like

A reader can answer "what are the valid values", "what does it return on failure", and "is this required"
without reading a paragraph, and without finding a gap.

## How to

1. Structure by the thing being described, not by the task. One entry per parameter, flag, field, or error
   code, in a stable order — alphabetical or declaration order, chosen once.
2. Answer the same questions for every entry: type, whether required, default, valid range, what it does,
   and what happens when it is wrong. Uniformity is what makes scanning possible.
3. Be exhaustive. Reference that omits a parameter is worse than none, because the reader trusts it and then
   reads the source anyway.
4. State the type precisely and in the language's own terms: `integer`, `string (ISO 8601 date)`, not
   "a number" or "a date string".
5. Give one example per entry, inline, not in a separate examples page. An example the reader has to go
   looking for is an example they will not use.
6. List errors with their code, their meaning, and whether to retry. This is the part readers hit at the
   worst moment, and the part most often missing.
7. Generate what can be generated. A reference maintained by hand drifts from the code within one release;
   one generated from the schema or the type signature cannot.

## Worked example

| Field | Type | Required | Default | Notes |
|---|---|---|---|---|
| `retries` | integer, 0–10 | no | `2` | Attempts after the first. `0` disables retry. |
| `timeout_ms` | integer, > 0 | no | `10000` | Per attempt, not per request. |
| `on_error` | `fail` \| `skip` | no | `fail` | `skip` continues with the next item. |

Three rows, same shape, no prose. A reader finds the row and stops reading.

## Variations

- **Generated from source** for SDKs and OpenAPI: the build fails if a parameter is undocumented, which is
  the only reliable way to keep it complete.
- **CLI reference** generated from `--help` output, with a narrative how-to beside it for the common paths.
- **Error catalogue** as its own page, sorted by code, with the retry decision explicit — the one reference
  page people open during an incident.

## Where this bends

Assumes every entry has the same shape. Where behaviour differs by version the uniform entry hides the
difference; the table goes inside the entry and the uniformity is lost deliberately. `diataxis`

## Signals you got it wrong

- A parameter described as "optional" with no default given.
- Examples in a separate directory that nobody updates with the reference.
- An error code in production that appears in no table.
- Reference prose that explains the design instead of the field.
