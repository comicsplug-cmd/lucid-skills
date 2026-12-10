---
type: knowledge
kind: example
url: https://godtierads.com/
---

# Worked example: one variable per level

```
Objective first:
  sales -> conversions, value-based bidding
  leads -> lead form or qualified-lead event

Account
├── Campaign: sales / prospecting          (one objective)
│   ├── Ad set: EU / 25-44 / broad          (baseline)
│   └── Ad set: EU / 25-44 / interest       (one variable changed)
└── Archive: the Q3 test that stopped learning

Rule per level: change one thing.
Two ad sets with the same audience compete in the same auction and split
their own budget.
```

The objective is the root: it decides the bidding and the event before any
ad set exists. A campaign that has stopped learning is archived, not kept
because it once worked.

<https://godtierads.com/>

Cited by [Structure](../../Structure.md).
