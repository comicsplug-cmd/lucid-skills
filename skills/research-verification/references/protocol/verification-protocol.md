# Verification Protocol

## Decomposition

A question that cannot be answered by one source is not yet a question.

> "Should we use X?"
> → What does X do? (docs)
> → What does it require? (docs)
> → What is its current version and release cadence? (registry, changelog)
> → What are its known limitations? (issues, docs)
> → Who uses it in production at our scale? (case studies, job postings — tier 4)
> → What does it cost? (pricing page, with a date)

Each sub-question has one best source. Answer them separately, then synthesize. Synthesizing first
produces a conclusion looking for support.

## Execute before you read

The cheapest verification is running the thing.

| Claim | Verify by |
|---|---|
| "Flag `--json` exists" | `<tool> --help` |
| "Version 3 changed the default" | `<tool> --version`, then the changelog for that version |
| "The endpoint returns 404" | a request |
| "This function is deprecated" | the source annotation, or the compiler warning |
| "The package is maintained" | the registry's last-publish date |
| "This CSS property is supported" | the compatibility table, with a browser version |

If execution is impossible, say so and fall back to a tier 1–3 citation.

## Triangulation

For a consequential claim:

1. **Primary artifact** — the source, spec, or a run.
2. **Maintainer documentation** — does it agree?
3. **Independent third party** — a measurement, an audit, a different implementation.

Three sources that agree and are independent is a strong claim. Three that agree because they copied
each other is one source.

## Handling contradiction

Do not resolve it by picking the more convenient side. Do this:

```
Claim A: <statement> — <source, date>
Claim B: <statement> — <source, date>
Conflict: <what exactly differs — version, scope, measurement, definition>
Resolution: <what would settle it> | <or: settled by X, because tier 1>
Reported as: <the statement you will make, scoped to what is established>
```

Common benign explanations, in order to check first:

1. **Different versions.** Most conflicts are a version difference.
2. **Different scope.** "Supports X" may mean "in the enterprise tier".
3. **Different definitions.** "Latency" measured at p50 versus p99.
4. **One source is stale.** Check the dates.
5. **One source is wrong.** Last resort, and say so with evidence.

## Confidence language

Use these, and mean them:

| Phrase | Warrants |
|---|---|
| "Verified: …" | A run, or a tier 1 source read in full |
| "Documented: …" | Tier 2, current for the stated version |
| "Reported: …" | Tier 4, not independently checked |
| "Likely …" | Inference from verified facts, with the inference stated |
| "Unverified …" | A lead that could not be raised |
| "UNKNOWN" | Nothing established; state what would resolve it |

Never: "should work", "I believe", "it's generally accepted" — each hides the missing step.

## Record keeping

For a research task that will be relied on later, keep:

- The question, as asked.
- The sub-questions and the answer to each, with sources.
- What was searched and found nothing — this prevents repeating the search.
- The confidence level and the date.
- What would change the answer.

That last line is what makes a research artifact useful in six months, when the answer may have moved.

## When to stop

Stop when:

- Each sub-question has a tier 1–3 answer, or an explicit UNKNOWN.
- Further searching is returning sources that cite the ones you already have.
- The decision at stake does not justify more precision. A choice between two libraries rarely needs a
  benchmark; it needs the maintenance status and the license.
