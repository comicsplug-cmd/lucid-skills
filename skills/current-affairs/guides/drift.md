---
id: drift
component: drift
domain: current-affairs
summary: Set the recheck interval from how the source moves, not from a calendar habit.
load_when: Setting or changing a recheck date, or deciding what to check first — "how often should I check this".
bends_when: the source changes without a version — a recheck returns the same URL with different content and nothing records the diff
sources: [icmje, semver, endoflife, caniuse]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A recheck interval is a property of the source, not the topic.** An annual standard and a monthly API both look like "reference" but decay at different rates. → Set the interval from the source's cadence and name the thing that could move.

**A claim that can rot should sit where it can be replaced.** Burying a volatile fact in a durable guide makes the whole guide suspect when the fact moves. → Separate volatile claims from method.

**A source that changes without a version defeats rechecking.** The same address returns new content, and nothing records what changed between visits. → Cache the checked text or record a hash with the date.

## What good looks like

Each guide has a recheck date proportional to the volatility of its source: months for platform rules,
a year for annual standards, years for durable method. The interval is written down with a reason.

## How to

1. **Classify by source, not by topic.** A standard revised annually and a vendor API changed monthly
   both look like "reference" but need different intervals. The source's behaviour sets the clock.
2. **Use the source's own cadence where it has one.** ICMJE publishes yearly, so a claim citing it needs
   a check after each January. An unscheduled source needs a shorter default interval.
3. **Separate the claim from the method.** "Use INP for responsiveness" can rot; "measure before you
   optimise" cannot. Put volatile facts where they can be dated and replaced without rewriting the guide.
4. **Let version semantics guide urgency.** A major version change invalidates behaviour claims; a patch
   usually does not. Semantic Versioning is a convention, not a guarantee — check whether the project
   actually follows it.
5. **Shorten the interval after a miss.** If a claim was found stale by a user, the previous interval was
   too long. Record that, rather than just fixing the fact.
6. **Watch status as well as content.** A source can acquire a retraction or an erratum without its text
   changing. Crossref's open Retraction Watch data makes that checkable for papers.

## Worked example

```
Guide          volatile claim                    interval
android/platform  Play target API requirement    3 months
ai-engineering/*  MCP revision                   3 months
technical-research/*  ICMJE annual revision      12 months
language/*      plain-language principles        24 months
architecture/*  ISO 42010 edition                24 months
```

Each interval names the thing that could move. A blanket six months would check the durable guides too
often and the platform guides too rarely.

## Variations

- **Event-driven sources** — a security advisory can change any day. No interval is short enough; use a
  feed or an alert, and treat the interval as a fallback.
- **Legislation and regulation** — check on effective dates, not publication dates. A rule announced in
  March may bind in November.
- **Internal facts** — a product version or price changes with releases. Tie the check to the release
  calendar, not to a fixed month.
- **Source retired** — if the source disappears, the claim becomes unverifiable even if it was true.
  That is a finding, not a reason to leave the claim.

## Where this bends

Assumes the source is versioned. Where it changes without one, a recheck returns the same URL with different content and nothing records the diff. `icmje`

## Signals you got it wrong

- Every guide has the same recheck interval.
- A source with a known annual cadence is checked at random times.
- A volatile fact sits in the middle of a durable guide with no date.
- A user found the staleness before the sweep did.
