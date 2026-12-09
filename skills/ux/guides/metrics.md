---
id: metrics
component: metrics
domain: ux
summary: Pick the metric that answers the decision, define its instrument, and never report an average across segments.
load_when: Measuring a design's effect — "usability went up 12%" — or building a UX scorecard.
bends_when: the segments are the finding — an average across them is the number that hides the regression, and there is no aggregate worth reporting
sources: [measuringu, nng-severity]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**A metric that answers no decision is a dashboard entry.** Forty numbers guarantee none is acted on because no one can say what would change if one moved. → Choose from the decision and retire metrics nobody acts on.

**Self-report and behaviour measure different things and disagree.** Satisfaction measures memory and politeness as much as experience, while a backtrack measures the event; the disagreement is usually where the finding is. → Instrument both and report them side by side.

**An average across segments describes a population that does not exist.** New and returning users, or mobile and desktop, have different baselines, so a combined number can rise while the group you care about regresses. → Segment before averaging and report the segment that changed.

**Five participants give direction, not a percentage.** A rate quoted from five people will be repeated for a year as if it were measured, so the sample size has to travel with the number. → Report the sample size and a confidence interval alongside any rate.

## What good looks like

Each metric answers a question someone will act on, and carries its instrument, its window and its segment. Behavioural and self-reported numbers are reported side by side, because they disagree and the disagreement is the finding.

## How to

1. Choose from the decision, not from the dashboard: task success, time on task, error rate and satisfaction answer different questions and none substitutes for another.
2. Define the instrument. Success is completion of a named task within a defined scope — not "the user seemed happy".
3. Use the standard questionnaires so the number is comparable: SEQ for a single task's ease, SUS for perceived usability against published benchmarks.
4. Instrument the behaviour too — funnel steps, backtracking, repeated clicks, abandonment. Self-report measures memory and politeness as much as experience.
5. Segment before averaging. An average across new and returning users, or across devices, describes a population that does not exist.
6. Report the sample size and a confidence interval. Five participants give direction, not a percentage, and a percentage from five people will be quoted for a year.
7. Retire metrics nobody acts on. A scorecard of forty numbers is a scorecard of none.

## Worked example

```
metric        task success (checkout with a saved card)
instrument    moderated, 12 participants, 3 tasks
result        9/12 success, 4 of the 3 failures on the same step
behaviour     38% backtracked from the address step
```

The behavioural number explains the success number, which is why both are reported.

## Variations

- **HEART** (happiness, engagement, adoption, retention, task success) suits product-wide goals; it needs one goal signal and one metric per dimension, not all of them.
- **Benchmark studies** compare against competitors or a previous version; they need identical tasks and identical instruments or the comparison is fiction.
- **Longitudinal telemetry** measures retention of a design change over months, which a lab study cannot see.
- **Accessibility metrics** (keyboard completion, screen-reader success) belong in the same scorecard, not in a separate audit.

## Where this bends

Assumes an aggregate is meaningful. Where the segments are the finding, the average is the number that hides
the regression, and there is no total worth reporting. `measuringu`

## Signals you got it wrong

- "Usability improved 12%" from a five-person test with no baseline.
- Satisfaction measured but never task success.
- A single average across mobile and desktop.
- A dashboard nobody opens, built because a dashboard was requested.
- Metrics that changed definition between quarters, reported as a trend.
