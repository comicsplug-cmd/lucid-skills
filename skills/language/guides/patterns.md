---
id: patterns
component: patterns
domain: language
summary: A pattern is a named solution to a recurring problem, with its cost stated.
load_when: Rewriting the same sentence for the tenth time, or documenting a repeated writing problem — "I keep fixing the same mistake".
bends_when: the context differs from where the pattern was named — the name transfers and the forces that justified it do not
sources: [plainlanguage, google-style, total-annarchy, purdue-owl]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A pattern is a compressed decision, not a sentence shape.** Naming the recurring situation lets a writer reuse the decision without deriving it again. → Name the problem and the move in one sentence each.

**A pattern's justification is the forces it was named under.** The name travels between contexts and the forces do not, so a transplanted pattern keeps its authority while losing its reason. → State the limit and the cost beside every pattern.

**A pattern from the product's own text gets used.** An example from a style book is admired and then ignored because the reader cannot map it onto their sentence. → Keep a real before and after from the product.

**The value of a pattern set is recall, not coverage.** Writers consult the short set they remember; a forty-entry index is never opened. → Keep ten patterns that cover most reviews and retire the ones that stop appearing.

**A pattern lives where the mistake is made.** The writer meets the error in a draft, not in a handbook. → Link the pattern from the review comment at the point of the mistake.

## What good looks like

Recurring situations have named patterns — the problem, the move, the cost, and an example from the
product's own text. A writer can look one up instead of reinventing it.

## How to

1. **Name the problem, not the sentence.** "Announcing a change before saying what it means" is a
   pattern; "the first line of a release note" is a location.
2. **Give the move in one sentence.** "Lead with the consequence; put the mechanism in the second
   paragraph." A pattern that needs a page of explanation is a policy.
3. **State the cost or the limit.** Every pattern stops applying somewhere. "Lead with the consequence"
   fails when the consequence cannot be known yet, as in a security investigation.
4. **Use a real before and after.** A pattern from the product's own text gets used; one from a style
   book gets admired.
5. **Keep the set small.** Ten patterns that cover ninety per cent of reviews beat forty that cover all
   of them and nobody can recall.
6. **Retire patterns that stop paying.** If the same mistake no longer appears, the pattern has done its
   job or the product changed. Remove it.

## Worked example

```
Pattern:  status before explanation
Problem:  a reader meets the reason before they know what happened.
Move:     first sentence = what changed, including the time;
          second = what it means; then cause if known.
Limit:    if the cause is still unknown, say so and give the next
          update time. Do not wait for certainty.
Before:   "A configuration change caused elevated error rates."
After:    "Checkout was unavailable 09:12-10:40 UTC. It is restored.
          We will publish the cause by 16:00."
```

The limit is the important part: a pattern without one becomes a rule applied in the wrong situation.

## Variations

- **Product vocabulary** — recurring terms that are consistently misused become patterns with a
  definition. "Environment is not profile" is a pattern in one sentence.
- **Release notes** — consequence, scope, and action, in that order. The version number is metadata, not
  the news.
- **Error messages** — what happened, why, what to do. The limit is that a user-facing error must not
  disclose internals.
- **Code review comments** — describe the consequence and the change, not the preference. The pattern
  stops applying when the code is intentionally exceptional, and then the exception needs a comment.

## Where this bends

Assumes you share the forces the pattern was named for. A pattern lifted into a different context keeps its name
and loses its justification, which is how "repository" becomes a wrapper around an ORM. `total-annarchy`

## Signals you got it wrong

- A pattern with no example from the product.
- A pattern with no limit.
- Forty patterns and no index.
- The same issue keeps appearing because the pattern was written but never linked from the review.
