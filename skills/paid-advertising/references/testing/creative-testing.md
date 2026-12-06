# Creative Testing

## A test is a decision, not an experiment for its own sake

Before launch, write:

```markdown
Hypothesis:   A proof-led hook ("close in a day") outperforms a feature-led hook
              ("automated matching") on cost per signup for finance managers.
Variable:     hook (creative copy) — everything else identical
Sample:       ≥ 100 conversions per variant, or 14 days, whichever comes later
Decision:     adopt the winner if cost per signup is ≥ 15% lower with non-overlapping ranges
Owner:        [name]
Stop rule:    stop a variant at 2× the cost per signup of the leader after 50 conversions
```

If any line is missing, the test will be read after the fact to support a conclusion someone already
holds.

## One variable

| Test type | Variable | Everything else fixed |
|---|---|---|
| Hook | First line or first frame | Visual, format, audience, destination |
| Visual | Image or footage | Copy, audience, destination |
| Format | Static vs video vs carousel | Message, audience |
| Offer | Trial length, discount, guarantee | Creative treatment |
| Audience | Broad vs interest vs lookalike | Creative, destination |

Changing two variables produces a result you cannot attribute. It is still common, and it is still
unreadable.

## Creative matrix

For a campaign that needs volume, produce a matrix rather than a set of one-offs.

```
3 hooks × 2 visuals × 2 formats = 12 assets
```

| Dimension | Variants | Why |
|---|---|---|
| Hook | Problem-led, proof-led, outcome-led | Different buyers respond to different openings |
| Visual | Product in use, outcome, person | Demonstrates versus asserts |
| Format | 1:1, 4:5, 9:16, 16:9 | Placement, not preference |
| Length | 6s, 15s, 30s | Platform and attention window |

Refresh cadence: expect fatigue in 2–4 weeks for cold audiences. A drop in CTR with rising frequency is
the signal, not a calendar date.

## Sample requirements

| Conversions per variant | What can be concluded |
|---|---|
| < 30 | Nothing. Directional at best; do not declare a winner |
| 30–100 | Large differences (>30%) are visible; small ones are not |
| 100–300 | Moderate differences readable |
| 300+ | Small differences readable |

Also require: same audience, same dates, same destination, same bid strategy. Sequential tests in
different seasons are not comparisons.

## Reading results

| Pattern | Reading | Action |
|---|---|---|
| Winner with clear margin, stable over a week | Real | Adopt, then test the next variable |
| Winner in week 1, gone in week 2 | Novelty effect | Re-run with a longer window |
| All variants equal | Hook is not the constraint | Test offer, audience, or destination |
| One variant much cheaper but lower quality | Optimising for the wrong event | Check downstream conversion, not platform CPA |
| Results swing wildly day to day | Sample too small | Consolidate, extend, or stop testing |

## What a platform's "winner" means

Automated creative selection reports what won under its own objective, in its own attribution window,
on its own audience sample. It is a hypothesis for the next test, not a verdict on the message.

## Record

Keep a test log: hypothesis, dates, spend, results, decision, and what was learned. Six months later,
the log is the only defence against re-running the same failed test.

| # | Hypothesis | Dates | Spend | Result | Decision | Lesson |
|---|---|---|---|---|---|---|
| T1 | Proof hook beats feature hook | 12-01 → 12-14 | €1,800 | −22% CPA | Adopted | Proof travels; features need context |
| T2 | 9:16 beats 1:1 in feed | 12-15 → 12-21 | €900 | No difference | Kept both | Placement drives format, not performance |
