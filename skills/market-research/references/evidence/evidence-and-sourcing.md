# Evidence and Sourcing

## Three sizing methods, and when each is honest

| Method | How | Honest when | Fails when |
|---|---|---|---|
| **Top-down** | Total category spend × share obtainable | A credible total exists from a neutral body | The total comes from a vendor sizing its own market |
| **Bottom-up** | Count of buyers × price × frequency | Buyer count is observable | The count is inferred from a list you bought |
| **Analogous** | A comparable market's penetration applied | The analogy is argued, not assumed | The analogy is chosen because it gives the answer wanted |

Always run two. If they disagree by more than 2×, report both and the reason — the disagreement is the
finding, and it usually reveals a definition problem ("market" meaning spend vs seats vs accounts).

Show arithmetic:

```
UK accounting firms, 5–50 staff            18,400   (Companies House extract, 2026-11)
× share using dedicated reconciliation      22%    (review-site category penetration, 2026-09)
× annual software spend per firm          £1,150   (median of 6 public pricing pages, 2026-11)
= serviceable market                     £4.7m/yr
```

Each line has a source and a date. A reader can attack any line, which is the point.

## Confidence tiers

| Tier | Definition | May be used for |
|---|---|---|
| **High** | Primary source, current (≤90 days), directly observed | Budget decisions, plan assumptions |
| **Medium** | Secondary source, or primary but 3–12 months old | Directional planning, with a verification task |
| **Low** | Inference, single anecdote, or vendor-sourced | Hypothesis generation only |
| **Unknown** | Not determinable from available sources | Must be stated as unknown, with what would resolve it |

A finding moves down a tier when: the source sells the conclusion, the date is old, the sample is
undisclosed, or the metric definition is not stated.

## Evidence table

Every engagement produces one. It is the artifact a reviewer checks.

| # | Finding | Value | Source | Accessed | Tier | Notes |
|---|---|---|---|---|---|---|
| F1 | Competitor A entry price | £49/mo, 3 seats | a.example/pricing | 2026-12-06 | High | SSO gated at £99 tier |
| F2 | Category ad volume, Meta UK | 41 active ads | Meta Ad Library | 2026-12-06 | High | 6 advertisers, 30-day window |
| F3 | Buyer count, 5–50 staff | 18,400 | Companies House | 2026-11-28 | Medium | SIC filter approximate |
| F4 | Willingness to pay | £40–60/mo | 9 interviews | 2026-11-20 | Low | n=9, convenience sample |

## What is not evidence

- A vendor's own market-size graphic, unless the underlying study is public and neutral.
- "Industry reports say" with no report, year, or definition.
- A competitor's claimed customer count.
- Your own product analytics, when the question is about the market.
- A model's recollection of a statistic. Ever.

## Unknown handling

Write the unknown explicitly, with the resolution path:

```markdown
UNKNOWN: share of the segment already using a dedicated tool.
Why it matters: it bounds the greenfield opportunity (F3 assumes 22%, tier Medium).
To resolve: 15-question survey to 200 firms, or a paid panel; 2 weeks, ~£1,500.
Interim stance: plan assumes 15–25%; wave 1 tests it through search volume and CPA.
```

An unknown with a resolution path is professional. An unknown quietly replaced by a plausible number
is how a plan acquires a false foundation.

## Expiry

| Fact type | Re-check after |
|---|---|
| Competitor pricing, offers, creative | 30 days |
| Platform policy, ad formats, costs | 30 days |
| Market size, category structure | 12 months |
| Customer language, objections | 6 months |
| Regulatory context | 6 months, or on notice of change |

Stamp every deliverable with the research date. A finding presented without a date invites the reader
to assume it is current.
