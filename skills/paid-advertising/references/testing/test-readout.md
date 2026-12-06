# Test Readout

## Read the decision, not the dashboard

A readout answers: what did we ask, what did we see, what do we do, and what remains unknown.

```markdown
### Test T-14 — proof hook vs feature hook
Asked:      does a proof-led hook lower cost per signup for finance managers?
Ran:        2026-12-01 → 12-14 · €1,800 · 2 variants · 1 audience · 1 destination
Saw:        A: 148 signups, €6.10 · B: 121 signups, €7.42 (−18% for A)
Confidence: 90% interval on the difference: −26% to −8% (non-overlapping)
Decision:   adopt A; retest the visual next
Unknown:    whether the effect holds outside the UK, and in Q1 seasonality
```

## Sample and confidence

| Conversions per variant | What is readable |
|---|---|
| < 30 | Nothing. Directional at best |
| 30–100 | Differences > 30% |
| 100–300 | Differences > 15% |
| 300+ | Small differences |

Report the interval, not just the point estimate. "A is 18% cheaper" without an interval invites a
decision the data cannot support.

## Common misreads

| Observation | Wrong read | Right read |
|---|---|---|
| A leads in days 1–3 | A wins | Novelty; extend the window |
| A wins on CTR, loses on conversion | A wins | Wrong audience attracted |
| All variants equal | Nothing works | The tested variable is not the constraint |
| One variant much cheaper | Scale it | Check downstream quality first |
| Results swing daily | Noise to ignore | Sample too small; consolidate |

## Interaction effects

| Situation | Effect |
|---|---|
| New creative in a saturated audience | Temporary lift, then regression |
| Test run during a seasonal peak | Results do not transfer |
| Two tests in the same audience at once | Cells contaminate each other |
| Destination changed mid-test | The test measured two things |

Run one test per audience at a time, or split by audience rather than by time.

## Decision rules

| Result | Action |
|---|---|
| Winner, stable, interval excludes zero | Adopt; test the next variable |
| Inconclusive | Stop, or extend if the question matters |
| Loser with a clear interval | Record the lesson; do not retest for a year |
| Winner that harms a guardrail | Do not adopt; the guardrail wins |

## Test log

Keep one per account. Without it, the same test is re-run by the next person with a different opinion.

| # | Hypothesis | Dates | Spend | Result | Decision | Lesson |
|---|---|---|---|---|---|---|
| T-13 | 9:16 beats 1:1 in feed | 11-18 → 11-30 | €1,200 | No difference | Keep both | Placement drives format |
| T-14 | Proof hook beats feature hook | 12-01 → 12-14 | €1,800 | −18% CPA | Adopted | Proof travels |

## Reporting to a stakeholder

Three sentences: what changed, what it cost, what happens next. The table is an appendix.

> We tested a proof-led hook against a feature-led one for two weeks at €1,800. The proof hook lowered
> cost per signup by 18% with a clear interval. We are adopting it and testing the visual next.
