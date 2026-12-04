# Review Order and Severity

## Reading order

The order matters because attention is finite and the cheapest defects to find are not the most
expensive to miss.

| Pass | Question | Typical find |
|---|---|---|
| 1. Intent | What is this supposed to do, and does the diff do that? | Scope creep, missing requirement |
| 2. Structure | Which layers, which files, what is missing? | A migration without a rollback; a handler without a test |
| 3. Verify | Does it build, pass, lint? | Everything downstream is moot if not |
| 4. Correctness | Is the logic right at the boundaries? | Off-by-one, null handling, wrong comparison |
| 5. Security and data | Authorization, injection, secrets, PII | Missing permission check; secret in a log |
| 6. Error paths | What happens when each call fails? | Swallowed exception, lost user input |
| 7. Concurrency and state | What if two of these run at once? | Race, duplicate write, non-idempotent retry |
| 8. Design | Is this the right shape? | Premature abstraction, wrong ownership |
| 9. Naming and style | Last, and mostly automated | Consistency |

Do not start at pass 9. A review that opens with a naming comment sets a tone of nitpicking and the
author stops reading the substantive comments.

## Severity taxonomy

| Label | Meaning | Author action |
|---|---|---|
| **blocker** | Must not merge: correctness, security, data loss, broken build | Fix before merge |
| **major** | Should not merge without discussion: design flaw, missing error path, untested critical path | Fix or justify |
| **minor** | Real but not urgent: clarity, duplication, a better idiom | Fix now or file it |
| **nit** | Preference, optional | Take it or leave it, no reply needed |
| **question** | I do not understand this | Answer, then resolve |

Rules:

- **Every comment gets one.** An unlabeled comment forces the author to guess whether they can merge.
- **Blockers name the consequence.** "This will double-charge on retry" not "this is wrong".
- **Do not inflate.** A nit marked blocker trains the author to treat all blockers as nits.
- **Do not deflate.** A real data-loss path marked "minor" is how it ships.

## Per-layer checklists

### Logic

- Boundary values: zero, one, maximum, empty, negative.
- Null/absent handling at every input.
- Comparison direction and off-by-one in ranges.
- Integer division, rounding, and currency in floats.
- Timezone and clock assumptions.

### Data

- Does the query have an index for its filter and order?
- Is the write inside a transaction that should be?
- Is there an N+1 in a loop?
- Is the migration additive, and does it have a rollback?
- Does a retry create a duplicate?

### Security

- Authorization checked server-side, on this request, for this resource?
- Any user input reaching a query, a shell, a template, or a file path?
- Any secret, token, or PII in a log, an error message, or a URL?
- Any new dependency, and is it pinned and known?

### Error paths

- Every `?`/`await`/`try` — what happens on failure?
- Is the user's input preserved on failure?
- Is the error message actionable and free of internals?
- Does a partial failure leave inconsistent state?

### Interface

- Empty, loading, error, and success states present?
- Long content, many items, and narrow viewport handled?
- Keyboard path and focus behavior intact?

## What to skip

- Formatting, import order, trailing commas — a linter's job. If it is not automated, fix the config.
- Personal idiom with no behavioral difference.
- "I would have structured this differently" without a consequence.
- Anything you cannot explain in terms of what breaks.

## Sizing

Review quality drops with diff size. Above roughly 400 changed lines, defect detection falls and
approval-to-finish becomes the goal.

When a diff is too large:

1. Ask for it to be split by concern (refactor, then feature, then tests).
2. Or review it in named chunks, and say which chunks you actually reviewed.
3. Never approve the whole while having read a third — that is a signature, not a review.
