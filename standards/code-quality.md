# Code Quality Baseline

Language-agnostic. Syntax-level idiom belongs to the domain skill; this file holds the bar every
domain skill's guidance must satisfy.

## 1. Naming

- Names state **intent**, not type or mechanism. `retry_budget`, not `int2`.
- Booleans read as assertions: `is_expired`, `has_capacity`.
- No abbreviations outside the domain's own vocabulary. If a reader needs the glossary, rename.
- One name per concept across the codebase. Two names for one thing is a bug in the model.

## 2. Function and module size

- A function does one thing at one level of abstraction. If its body needs a comment to separate
  two phases, it is two functions.
- Cyclomatic complexity above ~10 is a review flag, not a hard limit. The real test: can a reviewer
  hold the whole function in their head while reading it once.
- Nesting deeper than three levels is a refactor signal. Extract, or invert with early returns.

## 3. Errors

- Handle errors where you have the information to act on them. Elsewhere, propagate.
- Never swallow an error silently. A caught-and-ignored exception is a future incident with the
  stack trace already deleted.
- Error messages carry: what failed, with what input, and what the caller can do.
- Distinguish **expected** failures (validation, not-found) from **bugs** (invariant violation).
  They take different paths: the first is a return value, the second is a panic/crash.
- No error message may contain a secret, token, credential, or full PII record.

## 4. Comments

- Comment **why**, not what. The code already says what.
- Delete commented-out code. Version control is the archive.
- Every non-obvious constant carries its justification and source.
- A comment that contradicts the code is worse than no comment — it is a trap.

## 5. Duplication

- Duplicate twice, abstract on the third occurrence — but only if the duplication is *conceptual*,
  not coincidental. Two functions that look alike today and change for different reasons are not
  duplicates.
- Copy-paste with small edits is the most expensive form of coupling. Name the variation instead.

## 6. Dependencies

- Every dependency is an attack surface, a build-time cost, and a maintenance liability.
- Prefer the standard library. Adding a dependency for one function is a net loss.
- Pin versions in applications, constrain ranges in libraries.
- A dependency with no maintenance activity in 24 months needs a recorded justification.

## 7. Reviewability

- A change should be reviewable in one sitting. If a diff is too large to review honestly, split it.
- Formatting churn and semantic change never share a commit.
- Every change states what it does and how it was verified.

## 8. Dead code

Delete it. Unused parameters, unreachable branches, feature flags past their expiry, and
"just in case" abstractions all cost every future reader. Recovery is one `git` command away.
