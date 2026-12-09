---
id: author
component: author
domain: code-review
summary: Write the description the reviewer needs, and self-review before anyone else does.
load_when: Submitting a change, or a review keeps coming back with the same questions — "my PR keeps getting the same comments".
bends_when: the change is a revert — the description needs why it was reverted, not why it was written
sources: [google-small-cls, google-review]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A description answers what the diff cannot say.** A diff shows what changed, never why it was chosen or why an earlier choice was undone; the reader reconstructs that at the cost of a round trip. → State intent and the fact that invalidated it, then name the hunk that deserves attention.

**Attention is a budget, not a blanket.** A reviewer can hold only a few questions at once, so a description that marks everything as important spends none of it usefully. → Point to the interesting part and say what can be skimmed.

**An unanswered comment is a decision recorded as silence.** The author cannot tell whether a thread was resolved, ignored, or misunderstood, and the next change inherits the ambiguity. → Close every thread with the reason, including the ones you declined to change.

## What good looks like

The reviewer opens the change already knowing what it does, why, and what to look at hardest — and finds
the obvious problems already fixed.

## How to

1. Write the description for someone with no context: what changed, why, and what you considered instead.
   The reviewer's first question is always "why", and a description that answers it removes a round trip.
2. Say where to look. "The interesting part is the retry in `client.py`; the rest is renames" directs
   attention better than any review tooling.
3. Self-review the diff before requesting review. Reading your own change in the diff view finds the
   leftover debug line, the commented-out block, and the file you did not mean to include.
4. Request review from the person who owns the code, and from whoever will maintain it. The owner catches
   design problems; the future maintainer catches the thing that will confuse them in six months.
5. Answer every comment, even the ones you disagree with, and say which ones you did not change and why. A
   resolved thread with no reply teaches the reviewer that comments go nowhere.
6. Split before you are asked to. A change that comes back "please split this" costs a day; the same split
   made while writing costs an hour.

## Worked example

```
Add idempotency keys to the payments client

Retries currently create duplicate charges: the client retries on a 503 and
the provider treats each attempt as a new request. This sends an
Idempotency-Key generated from (order_id, attempt_group), so a retry of the
same logical charge is deduplicated provider-side.

Look at: src/payments/client.py:88 — the key is derived before the retry
loop, not inside it. Everything else is the test file.

Considered: client-side dedupe with a local cache. Rejected because a
process restart loses it, which is exactly when retries happen.
```

Six lines, and the reviewer now knows where to spend their ten minutes.

## Variations

- **Draft change** for early design feedback before the code is finished — cheaper than a review of a
  finished change whose approach is wrong.
- **Reviewer's checklist in the description** for a team with recurring misses: "checked: null path, retry
  budget, migration order".
- **Pairing instead of review** when the change is small and the design is already agreed, which removes
  the round trip entirely.

## Where this bends

Assumes the change adds something. A revert needs why it was reverted, not why it was written. `google-review`

## Signals you got it wrong

- A description that restates the diff file by file.
- Review comments asking "why" on the first three changes in a row.
- A debug statement or commented-out block in the diff.
- The same reviewer requested every time, including for areas they do not own.
