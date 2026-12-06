# Consistency Audit

## Audit the shipped assets, not the deck

Collect what actually ran: live ads, published pages, emails, decks, social posts, support macros. The
brand book describes intent; the audit measures output.

## Method

| Step | Do | Record |
|---|---|---|
| 1 | Sample 15–25 assets across surfaces | URL, date, channel |
| 2 | For each, cite the rule it should satisfy | Rule id from the guidelines |
| 3 | Record the deviation | Screenshot plus the specific element |
| 4 | Classify | violation / drift / acceptable variation |
| 5 | Decide | fix the asset, or fix the rule |

## Classification

| Class | Meaning | Action |
|---|---|---|
| Violation | Contradicts a stated rule | Fix the asset; the rule stands |
| Drift | Consistent small departure, repeated | Consider changing the rule |
| Variation | Deliberate, surface-appropriate | Document as permitted |
| Gap | No rule covers it | Add a rule, or declare it free |

Drift is the useful signal. A rule broken the same way by five different people is a bad rule, not five
bad designers.

## What to check

| Dimension | Check | Common finding |
|---|---|---|
| Logo | Clear space, minimum size, colourway, no distortion | Stretched or recoloured in social templates |
| Palette | Token values, contrast pairs | Ad-hoc hex in campaign assets |
| Type | Family, weights, scale | Substitute font in a partner deck |
| Voice | Do/don't rules | Superlatives that violate the claims standard |
| Promise | Same promise everywhere | Three different value propositions |
| Proof | Same proof points | Claims with no evidence attached |
| Legal | Required lines present | Missing terms in paid social |

## Scoring without pretending precision

Report counts, not a single brand score.

```markdown
Assets audited: 22 · Violations: 7 · Drift: 5 · Gaps: 3
Most-broken rule: logo clear space (6 of 22) — templates ship without padding
Most-broken claim rule: superlatives without evidence (4 of 22)
Rules that are wrong: "always lead with the promise" — fails in 9:16 where the product must lead
```

A composite "brand consistency score" invites gaming. Counts invite fixes.

## Output

| Asset | Surface | Rule | Deviation | Class | Fix |
|---|---|---|---|---|---|
| Ad set A | paid social | Logo-03 | Logo at 0.8× clear space | Violation | Update template padding |
| Landing v2 | web | Voice-02 | "revolutionise" | Violation | Rewrite headline |
| Carousel B | social | — | No rule for 4:5 crop | Gap | Add crop rule |

## After the audit

1. Fix violations in the template, not just the asset — otherwise the next asset repeats it.
2. Rewrite or delete rules that produced drift.
3. Add rules for gaps, with an example.
4. Re-audit in 90 days with the same method, and compare counts.

An audit that produces a document but no template change is a report, not a fix.
