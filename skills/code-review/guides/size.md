---
id: size
component: size
domain: code-review
summary: One self-contained pull request, around 100 lines, split before you start.
load_when: A pull request is growing, or a review is taking days — "this PR has been open for a week".
bends_when: the split produces two changes that cannot ship separately — the small pull request is then a broken one
sources: [google-small-cls, google-review]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A change's cost is context, not lines.** Fifty files demand fifty separate loads of context, while a nine-hundred-line deletion demands almost none. → Count files and the kind of change as well as the line total.

**Splitting is a design decision with a deployability constraint.** A half that cannot land on its own is not a smaller change but a broken one, however reviewable it looks. → Split along seams that ship independently, and stack the halves when they cannot.

**Splitting while writing is cheaper than carving afterwards.** The seams are visible while the change is being made and hidden once it is a finished diff. → Split as you go, before someone asks you to.

## What good looks like

A pull request does one thing, carries its own tests, and can be described in a sentence that a reviewer
reads before opening the diff.

## How to

1. Aim for one self-contained change. Google's guidance: 100 lines is usually reasonable, 1000 usually too
   large, and there is no hard rule — the reviewer's judgement decides.
2. Count files as well as lines. 200 lines in one file can be fine; the same 200 spread over 50 files is
   usually too large, because each file needs its own context loaded.
3. Split before writing, not after. Stacked changes (each based on the previous), splitting by file
   ownership, and splitting by layer are all cheaper than carving up a finished diff.
4. Keep refactorings out of feature changes. Moving and renaming in one commit and fixing a bug in the next
   means the reviewer can read each; combined, neither is reviewable.
5. Include the tests in the same change. Tests are what let the reviewer believe the behaviour without
   reading every line. Independent test additions — coverage for code that has none — can land first, which
   makes the refactoring after them safe.
6. Count a whole-file deletion as roughly one line. Reviewers read deletions fast, and pretending otherwise
   pushes work into unnecessary splits.

## Worked example

| Change | Lines | Files | Verdict |
|---|---|---|---|
| add `retry` to the HTTP client | 90 | 3 | one review |
| same, plus reformat the client | 400 | 12 | split the reformat |
| delete a dead module | 900 | 1 | one review, it is a deletion |
| new endpoint + schema + client | 700 | 30 | stack: schema, endpoint, client |

The last row is the common failure: three changes that each review in an hour, sent as one that reviews in
none.

## Variations

- **Stacked changes** when the parts genuinely depend on each other: the reviewer reads the first while the
  author writes the second, and nothing waits.
- **Large generated changes** — a codemod, a dependency bump — reviewed by verifying the tool and sampling
  the output rather than reading every hunk.
- **Emergency fixes** reviewed after merge, with the size rule suspended and the postmortem covering it.

## Where this bends

Assumes the split can ship. Where two halves cannot land separately, a small pull request is a broken one. `google-small-cls`

## Signals you got it wrong

- A change described as "miscellaneous fixes".
- A diff where the reviewer scrolls to the end and approves.
- A review in progress for a week, with the branch drifting from main.
- Every change touching the same three files, because nothing is ever split.
