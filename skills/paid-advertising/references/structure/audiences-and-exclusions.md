# Audiences and Exclusions

## Audience layers

| Layer | Purpose | Sizing rule |
|---|---|---|
| Core | The ICP, broad enough to exit learning | Large enough for ~50 events/week per campaign |
| Expansion | Adjacent or lookalike | Only after the core is stable |
| Retargeting | People who showed intent | Cap frequency; exclude recent converters |
| Exclusions | Customers, employees, competitors, unqualified | Always on |

## Targeting inputs, ranked

| Input | Strength | Risk |
|---|---|---|
| Observed behaviour (site, product) | Highest intent | Consent and privacy limits |
| First-party customer list | High, if clean | Staleness, consent basis |
| Lookalike from high-value customers | Medium-high | Inherits the seed's bias |
| Interest and affinity | Medium | Broad, imprecise |
| Demographic | Low alone | Sensitive-attribute rules |
| Broad with creative-led targeting | High at scale | Needs strong creative and volume |

Broad targeting plus a strong creative now outperforms narrow interest stacks on most large platforms,
because the platform's model finds the audience. This holds only when conversion volume is sufficient to
learn.

## Exclusions that pay for themselves

| Exclusion | Why | Effect |
|---|---|---|
| Existing customers | Paying to re-acquire | Immediate CPA improvement |
| Recent trialists | Already in the funnel | Fewer wasted impressions |
| Employees and agencies | Skew reporting | Cleaner data |
| Unqualified geographies | No service, no shipping | Removes impossible conversions |
| Competitor employees | Research, not buying | Small but free |
| 90-day converters | Frequency burn | Better experience |

Exclusions belong in the account structure, not in a note.

## Overlap and cannibalisation

| Symptom | Cause | Fix |
|---|---|---|
| One ad set takes 90% of spend | Overlapping audiences | Merge, or exclude the winner's audience |
| Frequency climbs, CTR falls | Same people, more ads | Widen audience or cap frequency |
| Retargeting ROAS looks great | It reaches people already converting | Holdout before scaling |
| Brand search cheap, non-brand expensive | Brand captures created demand | Judge them together |

## Sensitive attributes

Platforms restrict targeting by health, financial hardship, ethnicity, religion, sexual orientation, and
political affiliation. Two rules:

1. Do not infer a sensitive attribute from behaviour to build an audience.
2. Do not exclude a protected group to "improve" performance.

Where a product legitimately serves a sensitive need, use contextual placement rather than
attribute-based targeting.

## Sizing before launch

| Check | Minimum | If below |
|---|---|---|
| Estimated reachable audience | 10× the daily impressions you need | Widen or choose another channel |
| Expected events/week | ~50 per campaign | Consolidate campaigns |
| Creative variants available | 3 per ad set | Reduce ad sets |

## Documentation

```markdown
Core:        broad, 25–54, UK, all placements except audience network
Expansion:   lookalike 2% of 180-day customers (min. 1,000 seed)
Retargeting: 30-day site visitors, excluding converters and trialists
Exclusions:  customers, employees, 90-day trialists, unserved regions
Sensitive:   no health, financial-hardship, or political inference used
```
