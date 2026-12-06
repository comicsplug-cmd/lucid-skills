# Account Structure

## Structure serves the learning system

Every major platform optimises by pooling data within a campaign. Splitting budget across many small
campaigns starves each of the volume it needs to exit the learning phase and stabilise.

| Symptom | Structural cause | Fix |
|---|---|---|
| "Learning limited" for weeks | Too many campaigns, too little budget each | Consolidate; fund fewer campaigns properly |
| Cost per result unstable day to day | Audience too small, or budget too thin | Widen audience or raise budget |
| One ad set consumes 90% of spend | Overlapping audiences | Merge, or exclude the winner's audience |
| Great results that vanish on scale | Frequency cap reached, audience saturated | Expand audience before raising budget |

## Hierarchy

```
Account
└── Campaign        objective + budget + bidding        (the optimisation unit)
    └── Ad set      audience + placement + schedule    (the targeting unit)
        └── Ad      creative + destination             (the message unit)
```

Rule of thumb: **campaigns follow objectives, ad sets follow audiences, ads follow messages.** A
campaign with two objectives is two campaigns.

## Consolidation test

Before creating a new campaign, answer:

1. Does it need a different budget or bid strategy? If no, it is an ad set.
2. Does it need a different objective or conversion event? If no, it is an ad set.
3. Does it serve a genuinely different audience that must not see the other's ads? If no, it is an ad.

Every "yes" adds a learning phase and a reporting split. Most accounts need fewer campaigns than they
have.

## Audience design

| Layer | Purpose | Rule |
|---|---|---|
| Core | The audience the product is for | Broad enough to exit learning; specific enough to convert |
| Expansion | Adjacent or lookalike | Only after core is stable |
| Retargeting | People who showed intent | Cap frequency; exclude recent converters |
| Exclusions | Customers, employees, competitors, unqualified | Exclusions are cheaper than optimisation |

Exclusions belong in the structure, not in a note. An unexcluded customer list pays to re-acquire people
who already bought.

## Naming

A name that encodes the decision makes reporting possible without a spreadsheet.

```
[objective]_[audience]_[geo]_[creative-theme]_[date]
conv_uk-finance_broad_proof-v2_2026-12
```

Names are a data model. Changing the convention mid-flight breaks every comparison.

## Learning phase

Most platforms need roughly 50 optimisation events per campaign per week to stabilise. Below that,
delivery is erratic and results are not readable.

| Weekly conversions | What is possible |
|---|---|
| < 10 | Broad targeting, one campaign, one objective; expect noise |
| 10–50 | Two to three campaigns; tests are directional only |
| 50–200 | Reliable optimisation; creative tests readable |
| 200+ | Full testing matrix, audience expansion, incrementality tests |

Do not run a 12-cell test at 20 conversions a week. It will produce 12 unreadable results.

## Landing and destination

| Mismatch | Effect |
|---|---|
| Ad promises a discount, page has none | Bounce, quality score damage |
| Ad targets a query, page is the homepage | Wasted click, weak relevance |
| Mobile ad to a desktop-only flow | Drop-off at load |
| Ad claims a feature the product lacks | Policy risk and refunds |

Destination is part of the campaign build, not a later detail. Specify it in the build sheet with the
expected headline match.

## Build sheet

Before touching an account, produce one:

```markdown
Objective:        conversions — event: signup_complete (verified firing: yes, 2026-12-05)
Budget:           €4,000/month, cap €150/day
Structure:        1 campaign · 3 ad sets (broad / lookalike 2% / retargeting 30d)
Exclusions:       customers, 90-day trialists, employees
Bidding:          maximise conversions, target CPA €45 after 30 conversions
Placements:       feed + reels, exclude audience network
Destination:      /pricing-v2, headline match: "Close in a day"
Assets required:  3 static (1:1, 4:5), 2 video (9:16, 15s)
Policy pre-check: no restricted claims, no before/after imagery
Approval:         [name, date, cap]
```
