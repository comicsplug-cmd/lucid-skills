---
type: knowledge
kind: example
url: https://sre.google/sre-book/table-of-contents/
---

# Worked example: a rollout with an abort condition

```
Step 1  expand the schema (backward compatible), deploy nothing
Step 2  deploy the code behind flag `new_charge_flow`
        owner: payments, remove by 2027-01-15
Step 3  canary 5%
        abort if p95 > 400ms OR error rate > 1% for 10 minutes
Step 4  25%, then 100%, same threshold and window
Rollback: redeploy the previous digest (kept), then flip the flag off.
```

A canary cannot undo a schema the new code already wrote. Expanding the schema
and deploying the code as separate steps is what keeps each step reversible.

<https://sre.google/sre-book/table-of-contents/>

Cited by [Rollout](../../Rollout.md).
