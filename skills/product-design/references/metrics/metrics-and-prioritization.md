# Metrics and Prioritization

## Metric design

A usable metric is: **specific, movable by this work, and not trivially gamed.**

| Bad metric | Why | Better |
|---|---|---|
| Page views | Rises when navigation is confusing | Task completion rate |
| Clicks | Rises when the button is hard to find | Time to complete, with a correctness check |
| Tickets closed | Rises when tickets are closed without solving | Reopen rate, time to resolution |
| DAU | Rises with a notification spam campaign | Weekly active users completing a core action |
| "Engagement" | Undefined | Name the action and the frequency |

### Leading and lagging

Lagging metrics (revenue, churn, retention) confirm outcomes but arrive too late to steer.
Leading metrics (activation rate, time to first value, error rate) move sooner and are actionable.
Choose one of each: the leading metric as the working signal, the lagging metric as the check.

### Counter-metrics

Every primary metric needs a guardrail that must not degrade. This is the single highest-value
practice in this document, because the failure mode of an unguarded metric is a team optimizing
the number while damaging the product.

| Primary | Counter | What it catches |
|---|---|---|
| Task completion rate | Median time on task | Completion by making the task trivial |
| Throughput | Error rate | Speed bought with correctness |
| Signups | 7-day retention | Registration pushed onto the wrong people |
| Support resolution time | Reopen rate | Closing tickets without solving |
| Adoption of a feature | Support tickets about it | Adoption via confusion |

If the counter-metric cannot be measured yet, say so, and treat the primary metric as provisional.

## Goodhart's law, practically

*When a measure becomes a target, it ceases to be a good measure.*

Three defenses:

1. **Never one number.** Pair it, always.
2. **Review the metric's definition** when it improves sharply. A sudden jump is a definition
   problem more often than a product win.
3. **Keep a qualitative channel open** — support tickets, session review, direct conversation — so
   the number can be contradicted by reality.

## Prioritization frameworks

### RICE

`(Reach × Impact × Confidence) / Effort`

- **Reach**: how many users in a period. A number, not "many".
- **Impact**: effect per user, on a stated scale (0.25 minimal → 3 massive).
- **Confidence**: 100% / 80% / 50%. This is where honesty is required; most teams mark everything
  80%.
- **Effort**: person-weeks.

*Fails when:* confidence is uniformly high, or effort is estimated by whoever wants the feature
most. Use it to structure a conversation, not to produce a ranking.

### WSJF

`Cost of Delay / Job Size`, where cost of delay sums user value, time criticality, and risk
reduction.

*Fails when:* the three components are scored on incomparable scales, which is most of the time.
Useful mainly for forcing "why now?" into the discussion.

### MoSCoW

Must / Should / Could / Won't.

*Fails when:* everything is a Must. Enforce the rule: if dropping a Must still leaves a usable
product, it was a Should. Cap Musts at roughly 60% of effort.

### Cost of delay, alone

Often enough by itself: *what does a month of waiting cost?* If the answer is "nothing", the item
belongs at the bottom regardless of its score.

## Choosing a framework

| Situation | Use |
|---|---|
| Many small items, similar effort | Cost of delay |
| Few large items, unclear value | RICE, for the conversation it forces |
| Fixed deadline, must cut scope | MoSCoW with a hard Must cap |
| Sequencing within a release | Story mapping slice |

Do not average frameworks. Two rankings that disagree mean the inputs are guesses, and averaging
hides that rather than resolving it.

## Definition of done for a feature

A feature is done when:

- The primary metric is instrumented and visible.
- The counter-metric is instrumented.
- The non-goals are still excluded.
- The failure states exist and are specified.
- Someone owns the number after launch, by name.
