---
id: outcomes
component: outcomes
domain: product-management
summary: Decide what counts as success before shipping, so "did the feature work" has an answer.
load_when: Shipping a feature, or asked whether it worked — "did this feature do anything".
bends_when: the effect lands after the measurement window — retention moves in a quarter the team is no longer accountable for
sources: [ost, rice]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**A baseline measured after launch is chosen to fit.** Once the change exists, the comparison point can be picked to make the result look good; measuring before removes that freedom. → Record the baseline and its date before the build starts.

**A decision written down before the result is the only one that cannot be rationalised.** After the number arrives, every miss has a story about confounding or seasonality; pre-committing which result triggers which action removes the story from the decision. → Write the hit and miss branches in advance and follow them literally.

**A leading proxy is a bet about the lagging measure.** It earns trust only if it has been shown to move when the outcome moves, and a quarter later the team may be gone while the proxy is still quoted as proof. → Name the proxy, state the evidence linking it, and re-check the link once the outcome matures.

**A miss is information about the problem model.** A feature that failed to move the metric falsifies some assumption about the circumstance, which is more valuable than an explanation of why the metric was wrong. → Record which assumption the miss disproved and revise the problem statement.

## What good looks like

A metric, a baseline, a target, and a date — agreed before the work starts, so whether the feature
worked is a measurement rather than a narrative. Plus a stated decision rule for what happens if the
number misses.

## How to

1. **Write the outcome before the build.** One behaviour metric tied to the problem statement, with a
   baseline measured now. A baseline measured after launch is a baseline chosen to fit.
2. **Pick a leading and a lagging measure.** The lagging one is the business result; the leading one
   moves first and tells you within days whether you are on course.
3. **Pre-commit the decision.** If it hits, expand; if it misses, remove or revise. Written down
   beforehand, because afterwards every result is explainable.
4. **Instrument the path, not the feature.** Adoption of a button is not the outcome; the task
   completing is. Measure the job, since that is what the problem statement was about.
5. **Give it a fair window.** Decide in advance how long the measurement runs and what confounds it —
   a launch, a season, a price change. A result read during a confound is not a result.
6. **Report the miss as a finding.** A feature that did not move the metric is information about the
   problem model, and the most valuable thing to write down is which assumption was wrong.

## Worked example

```
Problem   Monday order entry takes 90 min.
Shipped   "Repeat last week".

Outcome   Median time to submit a repeat order: 90 min -> 20 min.
Leading   % of repeat orders started from the repeat flow.
Baseline  90 min median, n=41, week of 2026-11-02.
Target    <=30 min median by 2026-02-01.
Decision  Hit: extend to scheduled repeats.
          Miss but adoption high: the flow is right, the speed is not.
          Miss and adoption low: the problem was framed wrong — re-interview.
```

The third branch is the one teams skip, and it is the one that produces learning.

## Variations

- **Internal tools** — time saved per task, measured by observation, not self-report. People
  overestimate savings reliably.
- **B2B contracts** — the buyer's outcome and the user's outcome differ. Measure both or you will
  optimise the demo.
- **Removal** — deleting a feature is an experiment too; watch for the support tickets that reveal who
  depended on it.
- **Platform work** — the outcome is other teams' cycle time. Ask them before and after; they will tell
  you plainly.

## Where this bends

Assumes the outcome is visible in the window. Retention and habit effects arrive after the quarter closes, so
the decision is made on a leading proxy that may not track the outcome. `rice`

## Signals you got it wrong

- The success metric was chosen after the launch.
- The report describes what was built, not what changed.
- Adoption is the metric and nothing about the task is measured.
- A miss produced an explanation but no revision of the problem model.
