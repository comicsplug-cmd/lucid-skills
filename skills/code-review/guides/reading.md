---
id: reading
component: reading
domain: code-review
summary: Read for intent, then tests, then the hunks that can break something.
load_when: Opening a diff, especially a large one — "this diff is 2000 lines".
bends_when: the diff is generated — reading line by line reviews the output, not the input
sources: [google-reviewer, google-review]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**Tests state the intended behaviour in a form the code can be checked against.** They are the part of the change most likely to survive a skim intact and most revealing when absent. → Read them before the hunks, and treat a missing test as a finding.

**Risk is not distributed evenly across lines.** A getter and a transaction occupy the same number of lines but not the same capacity to cause harm, and absence is invisible in a diff. → Scan for shape, then spend the close read on writes, boundaries, error paths, and what was never written.

**The artefact worth reading is the input, not the output.** A generated diff is faithful to its generator; finding a defect in a line reviews the tool's luck rather than its rules. → For generated code, read the generator and sample the output.

## What good looks like

The reviewer can say in one sentence what the change does, and has spent their attention on the two or
three hunks where a bug could hide.

## How to

1. Read the description and the linked ticket. If the change cannot be summarised in a sentence, that is
   the first comment.
2. Read the tests next. They state the intended behaviour in a form you can check against the code, and a
   missing test is a finding in itself.
3. Scan the diff for shape before reading it for detail: what files, what size, what is new versus moved.
   Most diffs are mostly moved code, and reading moves as logic wastes the review.
4. Read the risky hunks closely — concurrency, error paths, boundary conditions, permission checks, anything
   that writes. Skim the rest; a getter does not need a line-by-line read.
5. Check what is absent. The missing null check, the unhandled error branch, the migration that was not
   written, the test that was not updated. Absence is invisible in a diff and is where most defects are.
6. Verify the change does not break the build for others — a schema change that lands before the code that
   reads it, or a config flag defaulted the wrong way.

## Worked example

| Pass | Looking at | Time |
|---|---|---|
| 1 | description, tests | 2 min |
| 2 | file list, diff shape | 1 min |
| 3 | error paths, writes, boundaries | 10 min |
| 4 | the rest, quickly | 3 min |
| 5 | what is missing | 2 min |

Fifteen minutes for a hundred-line change, with most of it on pass 3. A review that spends its time evenly
across the diff spends it on the least risky lines.

## Variations

- **Checkout and run it** when the behaviour is hard to judge from reading — a UI change, a performance
  claim, anything with a number in the description.
- **Diff against the previous revision** on a re-review, so the second round costs what the delta costs
  rather than the whole change again.
- **Two reviewers, split by concern** on a change that spans areas: one reads the data path, one the
  interface.

## Where this bends

Assumes the diff was written by a person. A generated diff is reviewed as output, and the input — the generator — is what needs reading. `google-reviewer`

## Signals you got it wrong

- Comments on line 3 of a 900-line diff and none on the transaction in the middle.
- Approval without opening the tests.
- A defect that ships in a code path the reviewer never scrolled to.
- Re-reading the whole change on every revision.
