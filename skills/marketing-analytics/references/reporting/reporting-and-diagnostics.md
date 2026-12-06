# Reporting and Diagnostics

## Readout structure

A readout answers four questions in this order.

```markdown
### Campaign readout — [name, dates]
1. What did we set out to do?      objective, target, baseline
2. What happened?                  primary metric, guardrail, spend
3. Why?                            evidence, segments, tests
4. What changes?                   decision, next test, what stays unknown
```

Charts support the answer. They are not the answer.

## Reconciliation

Three numbers should agree and will not.

| Source | Counts | Typical bias |
|---|---|---|
| Ad platform | Clicks it sold, conversions it observed or modelled | Over-counts: view-through, modelled, duplicate |
| Analytics | Sessions and events on site | Under-counts: consent, blockers, cross-device |
| CRM or billing | Actual customers and revenue | Authoritative, but lagged and incomplete |

Report all three, and the gap:

```markdown
Platform:  412 conversions · Analytics: 356 · CRM: 298 qualified
Gap:       platform − CRM = 114 (28%) — view-through (7d), duplicate purchase event (fixed 12-04),
           and 22 leads that did not qualify.
Stance:    CRM is authoritative for cost per qualified lead.
```

A gap explained is a finding. A gap averaged away is a lie with a spreadsheet.

## Diagnostics

| Symptom | Check first | Then |
|---|---|---|
| Spend up, conversions flat | Tracking intact? | Creative fatigue, audience saturation |
| Conversions up, revenue flat | Event value, plan mix | Cheap-plan skew, discount abuse |
| CTR high, bounce high | Landing page match | Page speed, mobile layout |
| One channel's CPA spikes | Platform change, bid change | Competitor entry, seasonality |
| Reports disagree by channel | Attribution window, duplicate events | Identity resolution, consent |

## Uncertainty

State it, every time.

| Source of uncertainty | How to state it |
|---|---|
| Small sample | "n=34 conversions; interval wide; treat as directional" |
| Attribution window | "30-day click; late conversions not counted" |
| Modelled data | "platform-modelled; not observed" |
| Confounded period | "overlapped with a price change on 12-02" |
| Consent loss | "18% of sessions untracked; assume similar behaviour" |

## Null and negative results

A result that did not work is a result.

| Situation | Report as |
|---|---|
| No difference between variants | "No detectable difference at this sample; the hook is not the constraint" |
| Test underpowered | "Inconclusive; needed ~X conversions, observed Y" |
| Channel below threshold | "Stopped at day 21 per the kill criterion; cost per lead 2.1× ceiling" |
| Regression after a change | "Conversion rate fell 12% after the template change; reverted 12-05" |

Dressing a null result as a win is how a programme spends a year optimising noise.

## Cadence

| Report | Frequency | Audience | Content |
|---|---|---|---|
| Pulse | Daily during launch | Operator | Spend, conversions, anomalies |
| Weekly | Weekly | Marketing lead | Channel performance, tests, decisions |
| Monthly | Monthly | Business | Contribution, CAC, guardrails, next bets |
| Post-campaign | Once | Stakeholders | Full readout, lessons, what changes |

## Dashboard requirements

- Every metric has a definition visible on hover or in a linked glossary.
- Every chart states its window and its source.
- Comparisons use the same period and the same definition.
- No metric without an owner.
- A stale dashboard is worse than none: show the last refresh time.

## The one-slide summary

```
Objective: [target] — Result: [actual] ([delta])
Spend: [x] · Cost per outcome: [y] (ceiling [z])
What worked: [one line, with evidence]
What did not: [one line, with evidence]
Decision: [continue / change / stop] — [what happens next]
Unknown: [the one thing that would change the decision]
```
