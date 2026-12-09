---
id: scope
component: scope
domain: code-review
summary: Review the design before the lines, and hold the diff to eight dimensions.
load_when: Reviewing a change, or unsure what a review is supposed to catch — "what am I supposed to look for".
bends_when: the change is a rename across forty files — design review is noise and the mechanical diff needs only a check
sources: [google-review, google-reviewer]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A change can be correct and still be wrong for the system.** Line correctness is downstream of shape; a design objection makes every detail comment noise. → Answer "should this exist, in this shape" before "is this line right".

**Dimensions have an order of consequence.** A design flaw survives a hundred perfect lines, while a style slip costs little to fix on the next revision. → Stop at the first failing dimension and leave the detail for later.

**A mechanical change has no design to review.** Renaming forty files changes no behaviour, so asking design questions of it manufactures objections where none can be answered. → For a mechanical diff, check the mechanism and let the design question go.

## What good looks like

The reviewer answers "should this exist, in this shape" before "is this line correct", and the change is
better after review in a way the author could not have found alone.

## How to

1. Read the description and the tests first. They tell you the intent; the diff tells you the
   implementation. Reviewing the diff without the intent produces comments about style and misses the
   design.
2. Hold the change to eight dimensions, in this order of consequence: **design** (is this the right shape
   for the system), **functionality** (does it do what the author intended, and is that good for users),
   **complexity** (could a colleague understand it), **tests** (do they prove the behaviour), **naming**,
   **comments**, **style**, **documentation**.
3. Stop at the first dimension that fails. A design objection makes line comments noise — say the design
   thing, and review the detail on the next revision.
4. Review the change, not the author. "This function has three responsibilities" is reviewable; "you always
   do this" is not.
5. Approve when the change improves the codebase, not when it is perfect. Waiting for perfect blocks work
   and teaches the author to send bigger changes later.
6. Say what you would accept. A comment that names the problem and a direction is actionable; one that
   only names the problem is a puzzle.

## Worked example

| Dimension | Question | Typical finding |
|---|---|---|
| design | is this the right place for the logic | retry policy implemented in three callers instead of the client |
| functionality | does it handle the empty case | `first()` on a list that can be empty |
| complexity | can it be read once | nested conditionals that a guard clause flattens |
| tests | does the test fail without the fix | test asserts the mock was called, not the outcome |

The design row is the expensive one to find later; the style row is the cheap one and the one reviewers
reach for first.

## Variations

- **Pair review** for a change whose design is unsettled: reviewing together costs one hour and saves three
  rounds of comments.
- **Domain review** by the owner of the affected area, and a separate review for the cross-cutting concern,
  when one person cannot judge both.
- **Post-merge review** for a revert or a hotfix, where blocking would cost more than the defect.

## Where this bends

Assumes the change needs design review. A rename across forty files is mechanical, and only the mechanical check applies. `google-review`

## Signals you got it wrong

- Thirty comments, all about formatting, and no comment about the approach.
- Approval on a change nobody could explain in one sentence.
- A review that took four days, so the next change arrived twice the size.
- The same design objection raised in review for the third time this quarter — it belongs in a guide.
