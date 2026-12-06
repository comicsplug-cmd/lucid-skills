# Problem Framing

## The problem statement

Four parts. If any is missing, the statement is not yet usable.

```
[Specific role] in [specific situation] cannot [achieve outcome]
because [obstacle], which costs [measurable consequence].
```

> A finance admin closing the month cannot tell which invoices were already reconciled, because
> reconciliation status lives in a separate spreadsheet, which costs roughly four hours of manual
> cross-checking per close.

That statement does not mention a table, a filter, or a button. Those come later, and several
solutions fit it.

### Smells that the statement is a solution in disguise

| Statement | Smell |
|---|---|
| "Add a status column" | Names the UI |
| "Users want dark mode" | Names the solution; the problem may be eye strain at night, or glare, or preference |
| "Improve onboarding" | No person, no obstacle, no cost |
| "Make it faster" | No target, no measurement |
| "We need AI" | Technology looking for a problem |

## Segmentation

A segment is defined by **shared situation**, not demographics. Two admins in different companies
with the same job have more in common than two people in the same company with different jobs.

Useful axes: role and permission level; frequency of the task; scale of their data; skill level;
consequence of error.

Useless axes for design: age bracket, "technical versus non-technical" without a task, "power users"
without a definition.

State the segment as: *role + frequency + scale + consequence*. "A support agent handling 200
tickets a day, where a wrong merge is visible to the customer" is a segment. "SMBs" is a market.

## Evidence tiers

| Tier | Evidence | Weight |
|---|---|---|
| 1 | Observed behavior in product analytics, or a directly observed session | Strongest |
| 2 | Support ticket volume, sales-call patterns, documented complaints | Strong |
| 3 | Structured interviews with 5+ people in the segment | Moderate |
| 4 | A single stakeholder's assertion | Weak — label it |
| 5 | Analogy to a competitor's feature | Weakest — their users are not yours |

Label every claim with its tier. A tier-4 assertion presented as fact is how a roadmap fills with
features nobody uses.

## Story mapping

To find the thin vertical slice:

1. **Backbone** — the sequence of user activities, left to right, in the order they happen.
2. **Depth** — under each activity, the tasks that support it, ordered by necessity.
3. **Slice** — draw a horizontal line. Everything above it is the release.

The line should be drawn so that a user can complete the *whole* backbone, shallowly, rather than
one activity deeply. A release that does one step perfectly and blocks at step two is not a
release.

## The one-page brief

```
Problem        <four-part statement>
Who            <segment: role + frequency + scale + consequence>
Evidence       <tier and source for each claim>
Success        <primary metric> + <counter-metric>
Options        <A: requested> / <B: cheaper alternative> / <C: do nothing, cost X>
Scope          Must: …   Should: …   Could: …
Non-goals      <explicitly excluded, with the reason>
Assumptions    <each with how it will be validated>
Risks          <each with likelihood, impact, mitigation>
```

One page is a constraint, not a preference. If it does not fit, the thinking is not finished — or
the feature is actually three features.

## Saying no

A no is only useful with a reason and a path:

- **"Not now, because X"** — names the competing priority, and what would change the answer.
- **"Not this way, because Y"** — rejects the solution while keeping the problem open.
- **"Never, because Z"** — a values or strategy boundary, stated once and consistently.

"No" without a reason teaches the requester to escalate rather than to think.
