---
type: knowledge
kind: example
url: https://www.producttalk.org/opportunity-solution-tree/
---

# Worked example: a spec with an out-list

```
# Spec: saved search alerts

Problem     Users re-run the same search every morning.
Shape       A saved search that emails new results once a day.
Acceptance  After a new matching item is indexed, the owner receives one
            email within 24h. Observer: the owner. Threshold: 1 email/item.
Out         No digest, no per-item frequency, no mobile push.
Open        Delivery time zone: decided by the builder (default UTC).
            Pricing of alert volume: priced, needs PM (week 1).
```

Each line does one job:

- acceptance names an observer and a threshold, so "done" can be disputed
- the out-list is a decision made at week zero, not at week four
- every open question names who decides, or it becomes a change request

<https://www.producttalk.org/opportunity-solution-tree/>

Cited by [Specs](../../Specs.md).
