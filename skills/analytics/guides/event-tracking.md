---
id: event-tracking
component: event-tracking
domain: analytics
summary: Name events as noun_verb, version the schema, and test before shipping.
load_when: Implementing tracking, or a metric suddenly changes without a product release — "nothing shows up in my dashboard".
bends_when: the client was offline and the event sat in a queue — the timestamp is the flush time, not the event time
sources: [ga4, gtm, simoahava-gtm-versions]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**An event name is a query written in advance.** A convention chosen once makes every later query predictable; two conventions make every query depend on who wrote it. → Fix one naming pattern and treat a change to it as a versioned migration.

**A property's type is part of its meaning.** A field that is a string in one event and a number in the next cannot be aggregated across the boundary, and the failure appears only in the chart. → Keep properties flat and typed and version any change that alters a type.

**Identity is a rule, not a field.** Two ids for one person double-count and one id for two people corrupts every segment built on it. → Define the anonymous-to-known merge rule once and apply it on web, app and server alike.

**An offline event has two times.** The moment something happened and the moment it reached the collector differ by days on mobile, so the arrival timestamp attributes it to the wrong day. → Send an explicit event timestamp alongside the send time.

**The first production event is the worst place to find a broken name.** A staging property shows the exact event and properties before a campaign spends against them. → Test in staging and review generated container version summaries for what they omitted.

## What good looks like

Event names follow one convention, property names and types are stable across the product, and a schema
change is a reviewed change with a migration — the same discipline as an API contract.

## How to

1. **Use noun_verb names.** `order_submitted`, `checkout_started`. Verb-first or mixed conventions make
   queries depend on memory. One pattern, documented.
2. **Keep properties flat and typed.** `account_id` is a string every time; `duration_ms` is a number in
   milliseconds every time. An event that sends `duration` as "12s" once and 12000 later breaks every
   aggregate.
3. **Version the schema.** Add `schema_version` and handle both versions in the pipeline. A silent
   property rename is indistinguishable from a behaviour change in the chart.
4. **Send identity consistently.** One anonymous id before sign-in, one user id after, with a clear rule
   for merging. Two ids for the same person double-count; one id shared across people corrupts segments.
5. **Test in a staging property.** A debug view that shows the exact event and properties is cheaper than
   discovering a broken name after a campaign has spent.
6. **Do not collect what the plan does not use.** Personal data in an event property is a liability, and
   it is almost always there because someone thought it might be useful later.
7. **Name container versions.** Simo Ahava notes that GTM can generate version names and descriptions
   automatically, but they are a starting point: his example omitted 29 paused tags. Review and amend
   the summary so the container history stays a usable log.

## Worked example

```
Version 1  order_submitted {account_id, source, duration_ms}
Version 2  order_submitted {account_id, source, duration_ms,
                            schema_version: 2, repeat: true}

Pipeline rule: if schema_version == 1, repeat = false.
Report continues across the change; no break in the series.
```

Without the version, the day of the release shows a rise in repeat orders that never happened.

## Variations

- **Mobile** — offline events queue. Include an event timestamp distinct from the send time, or a
  three-day offline gap shifts data into the wrong day.
- **Server-side** — more reliable for revenue events, but it needs the same schema and identity rules.
  A server event and a browser event with different names double-count.
- **Consent mode** — tag behaviour changes with consent state. Test the declined path, not just the
  accepted one; the accepted path usually works by default.
- **Bots and internal traffic** — filter them at collection, and record the filter. A filter added later
  makes historical comparisons invalid.

## Where this bends

Assumes the event fires now. Offline it sits in a queue, and the timestamp is the flush time. `gtm`

## Signals you got it wrong

- Two names for the same action across web and app.
- A property that is a string in one event and a number in another.
- A metric that changed on a Tuesday with no release.
- No staging property, so the first production event is the test.
