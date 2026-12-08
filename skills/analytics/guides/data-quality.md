---
id: data-quality
component: data-quality
domain: analytics
summary: Assume the numbers are broken until the collection path has been checked.
load_when: A metric looks implausible, a series breaks, or before trusting a report — "the numbers look wrong".
bends_when: the breakage is silent and the dashboard stays up — a flat line and a real zero render identically
sources: [ga4, gtm, dbt-blog]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## What good looks like

Collection is monitored, gaps are visible, and a metric change is checked against a release, a tag
change, or a consent change before it is treated as behaviour.

## How to

1. **Check the collection path in order.** Is the event firing, is it named as expected, are properties
   present, is it reaching the property, is the filter excluding it. Most "behaviour changes" fail at
   step one.
2. **Keep a change log beside the chart.** Product releases, tag manager publishes, schema versions,
   consent changes and bot filters. A break with no entry in the log is the one to worry about.
3. **Monitor volume, not just values.** A 40% drop in events is a collection failure far more often than
   a 40% drop in users. An alert on daily event count catches it in a day.
4. **Treat missing consent as missing data.** Report coverage alongside the metric. A decline in
   measured conversions caused by a consent banner change is not a decline in conversions.
5. **Audit identity periodically.** Count users with duplicate ids and sessions with no user id. Both
   grow quietly and distort every per-user metric.
6. **Keep raw data long enough to recheck.** Aggregates cannot answer a new question about an old period.
   Decide the retention window before you need it.

## Worked example

```
Alert   daily order_submitted events down 38% on Thursday.
Check   product release Thursday? no.
        tag manager publish? yes — a trigger condition changed.
        firing in debug view? no.
Cause   collection, not behaviour.
Fix     restore trigger; annotate the chart for the two-day gap;
        estimate the missing conversions separately, and say it
        was an estimate.
```

The annotation is part of the fix. Without it, the gap becomes a trend in the next review.

## Variations

- **Bot traffic** — filter at collection and record the rule. A filter tightened today makes yesterday's
   numbers incomparable.
- **Cross-domain** — a broken linker shows up as a spike in referrals and new users. Check the domain
   list after any site change.
- **Offline and delayed** — mobile events can arrive days later. Report by event date, and restate the
   last few days when looking at recent trends.
- **Small samples** — a handful of users can swing a rate wildly. Show counts before percentages.

## Where this bends

Assumes breakage announces itself. A flat line and a real zero render identically, so the dashboard stays up through a pipeline that stopped. `dbt-blog`

## Signals you got it wrong

- A sudden step change with no matching entry in the change log.
- A rate moved and nobody checked the denominator.
- Consent coverage is not reported with the metric.
- Nobody can reconstruct last quarter's number from the raw data.
