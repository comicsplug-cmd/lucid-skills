---
id: monitoring
component: monitoring
domain: devops
summary: Alert on the symptoms users feel, with an error budget deciding how much of them is tolerable.
load_when: Setting up alerts or a service is paging too often — "we get 40 alerts a week and none of them matter".
bends_when: the symptom is a wrong answer rather than an error — no error rate moves and only a business metric catches it
sources: [sreweekly, sre-book]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A page should name a user-visible symptom and an action.** CPU above a threshold predicts nothing by itself, so it pages someone with nothing to do. → Write the SLI at the point the user experiences it and route every alert to an owner and a runbook.

**A budget turns an abstract target into a decision.** A 99.9 percent target over 30 days is about 43 minutes, which changes the conversation about whether to spend it. → Set the SLO from the product need and alert on burn rate rather than the raw threshold.

**Pages and tickets are enough severities.** A third category becomes a list nobody reads. → Page for fast burn and open a ticket for slow burn, then delete pages nobody acted on.

**A wrong answer moves no error rate.** A service that answers quickly and incorrectly is healthy by every infrastructure signal. → Add a business metric or a synthetic check for cases where the output is wrong rather than absent.

**A dashboard is for diagnosis, not decoration.** Twenty graphs without deploy markers cannot answer what changed. → Put latency, errors, saturation and traffic on one axis with deploy markers.

## What good looks like

Every page corresponds to a user-visible symptom and to an action someone can take. The service has a stated reliability target, and the alert fires when the budget for it is being spent too fast — not when a CPU crosses a line someone picked.

## How to

1. Write the SLI first: the proportion of requests that succeed within a latency threshold, measured at the point the user experiences it.
2. Set the SLO from what the product needs — 99.9% over 30 days is about 43 minutes of budget, and saying that number out loud changes the conversation.
3. Alert on burn rate rather than on the raw threshold. A fast burn (2% of the monthly budget in an hour) pages; a slow burn opens a ticket.
4. Keep two severities: page, and ticket. A third severity is a list nobody reads.
5. Route every alert to an owner and a runbook. An alert with no runbook is a question asked at 3am.
6. Dashboard for diagnosis, not for decoration: latency, error rate, saturation and traffic per service, with the deploy markers on the same axis.
7. Review the pages monthly and delete the ones nobody acted on. Alert fatigue is a configuration problem, and it is the reason real pages get ignored.

## Worked example

```yaml
alert: CheckoutFastBurn
expr:  sli_error_ratio{job="checkout"} > 14.4 * (1 - 0.999)
for:   2m
labels: { severity: page, owner: payments }
```

The multiplier is the burn rate: 14.4× the budget consumption over a one-hour window.

## Variations

- **Synthetic checks** catch a total outage that no internal metric sees, because the metrics pipeline is down with the service.
- **Saturation alerts** (queue depth, connection pool, disk) are leading indicators; they belong in tickets unless they predict a page within minutes.
- **Multi-window burn rates** reduce false pages: a fast window confirms, a long window prevents a blip from paging.
- **User-reported signals** (support tickets, crash rate) are SLIs too, and often the only ones that catch a wrong-but-fast service.

## Where this bends

Assumes the failure produces an error. A service that answers quickly and wrongly moves no error rate and no
latency percentile; only a business metric or a synthetic check sees it. `sre-book`

## Signals you got it wrong

- Alerts on CPU above 80%, which fires constantly and predicts nothing.
- Forty alerts a week, all acknowledged and none acted on.
- A dashboard with twenty graphs and no deploy markers.
- An SLO nobody can state, and an error budget nobody spends deliberately.
- A page with no runbook, resolved by the person who wrote the service, at 3am, from memory.
