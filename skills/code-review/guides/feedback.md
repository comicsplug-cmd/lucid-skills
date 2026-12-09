---
id: feedback
component: feedback
domain: code-review
summary: Label the weight of a comment, explain the reason, and say what you would accept.
load_when: Writing review comments, or a comment thread has stalled — "how do I say this without being rude".
bends_when: the disagreement is about taste — no reasoning settles it, and a tiebreaker has to be named
sources: [google-reviewer, google-review]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A comment's weight is information the author cannot infer.** Without a label the author guesses, and under uncertainty they guess that everything blocks the merge. → Label the weight in the first word so the comment is actionable without a reply.

**A reason travels; a preference does not.** A stated reason lets the author apply the same judgment to the next case, while a bare preference has to be re-litigated every time. → Explain what would break and offer the change you would accept.

**Reasoning reaches a limit where the disagreement is taste.** No argument settles a preference, so continuing to argue spends trust without changing the outcome. → Name the tiebreaker — an owner, a user outcome, or a decision taken outside the thread.

## What good looks like

The author can tell from each comment whether it blocks the merge, and what to do about it, without
asking.

## How to

1. Label the weight in the first word. `blocking:`, `nit:`, `question:`, `suggestion:`. Without a label the
   author guesses, and usually guesses that a nit blocks.
2. State the reason, not just the preference. "This runs inside the loop, so it is O(n) queries" gives the
   author something to check; "this is wrong" gives them a riddle.
3. Offer the change you would accept. A concrete alternative can be rejected on its merits; a vague
   objection can only be obeyed.
4. Ask rather than assert when you are not sure. "What happens if this is null?" is a real question and
   often the author has the answer; "this will crash" when it will not costs you credibility on the next
   comment.
5. Praise specifically when something is good. "The guard clause here makes the empty case obvious" tells
   the author what to keep doing; generic approval teaches nothing.
6. Close the thread when it is settled. An open thread the author has addressed is a question mark over
   the whole change.

## Worked example

```
nit: this could be a guard clause
  blocking: the retry loop re-reads config on each attempt, so a config
            change mid-retry changes behaviour between attempts.
            suggestion: read it once before the loop.
  question: is `id` guaranteed non-null here? The schema allows null.
```

Three comments, three weights, each one actionable without a reply.

## Variations

- **Conventional comment prefixes** (`praise:`, `nitpick:`, `thought:`, `issue:`) when a team wants a fixed
  vocabulary; the value is the convention, not the words.
- **A comment on the diff versus a comment on the change**: the first is about this line, the second is
  about the approach, and mixing them makes the author fix lines that the approach will delete.
- **Offline for the emotional ones.** A design disagreement with three rounds of replies is faster in a call,
  and leaves the diff for the outcome.

## Where this bends

Assumes reasoning settles it. Where the disagreement is taste, no argument resolves it and a tiebreaker has to be named. `google-reviewer`

## Signals you got it wrong

- A thread of eleven replies where nobody can say what would resolve it.
- The author addressing every comment and the reviewer re-raising them in different words.
- Comments that name a rule with no reason, so the author cannot apply it to the next case.
- Nitpicks on a change whose design is wrong.
