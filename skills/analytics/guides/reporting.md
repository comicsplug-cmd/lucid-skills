---
id: reporting
component: reporting
domain: analytics
summary: Lead with the decision, show the baseline, and make a dashboard answerable.
load_when: Building a dashboard or a review, or a report nobody acts on — "I need a dashboard".
bends_when: the audience is a committee — a decision-shaped report gets read as a status update
sources: [consumption, ga4, kaushik-measurement]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**A report that opens with charts delegates the conclusion.** A reader who must find their own takeaway treats the artefact as a status update and the meeting ends with no decision. → Open with the decision and the number that supports it.

**Week-on-week is noise for a small population.** A planned baseline and target give a change meaning that the previous period cannot supply. → Compare against the baseline from the plan and show the sample size beside the rate.

**A rate without its population is uncheckable.** The same percentage can describe a decisive shift or four people, and the reader cannot tell which. → Show the denominator next to every percentage and segment only by cuts that could change the decision.

**A caveat in a footnote stops being read by the third month.** The tracking change that explains the trend is the part most likely to be forgotten when the report is reused. → Put the caveat next to the trend it affects and label modelled or consent-filtered numbers on the chart.

**Self-service hands the definition to the reader.** A metric nobody can define becomes a number people argue about rather than a decision they make. → Publish the definition and source next to every self-service metric.

## What good looks like

A report opens with what changed and what to do, then shows the evidence. Every chart has a definition,
a time window, and a baseline; a reader can ask a follow-up question without requesting a new report.

## How to

1. **Start with the decision.** The first line is "ship / stop / investigate", then the number that
   supports it. A report that opens with twelve charts delegates the conclusion to the reader.
2. **Compare against a baseline, not the last period alone.** Week-on-week is noise for a small sample;
   a planned baseline and a target give the change meaning.
3. **Show the denominator.** A conversion rate without the population is uncheckable, and a small
   population makes a large-looking swing trivial.
4. **Segment by the questions in the plan.** Channel, cohort, geography — only the cuts that could change
   a decision. A dashboard with every dimension available is a dashboard nobody reads.
5. **Label the model and the coverage.** If numbers are modelled or consent-filtered, say so on the
   chart. A reader who discovers it later stops trusting the rest.
6. **Write the caveat in the report, not in a footnote.** If a tracking change happened in the window,
   put it next to the trend it affects.

## Worked example

```
Decision   keep the repeat-order flow; do not expand it yet.

Evidence   median task time 90 -> 28 min (target 30), n=41 before,
           n=37 after, 8 weeks. Adoption 31% of repeat orders.

Caveat     after week 6 the event schema changed (v1 -> v2);
           both versions are included and the pipeline maps them.

Next       expand to two more account cohorts; recheck in Q1.
```

The caveat is what makes the number usable six months later.

## Variations

- **Executive review** — one page, three numbers, one ask. Detail belongs in the appendix, not the cover.
- **Product team** — funnel plus the drop-off step, and the cohort split that explains it.
- **Real-time screens** — for operational failures, not trend analysis. A live counter invites
  over-reaction to noise.
- **Self-service** — give the definition and the source next to the metric. A metric nobody can define is
  a number people argue about.

## Where this bends

Assumes the reader decides. A committee reads a decision-shaped report as a status update, and nothing follows. `consumption`

## Signals you got it wrong

- The report states values with no recommendation.
- A rate has no denominator.
- A tracking change is invisible in the trend.
- The dashboard has more charts than the plan has questions.
