---
id: stakeholders
component: stakeholders
domain: product-management
summary: Name the decider for each class of decision, and escalate on a stated trigger rather than on frustration.
load_when: A decision is stuck between teams — "everyone agrees in the meeting and nothing happens".
bends_when: no single decider exists — authority is genuinely distributed, and naming a decider relocates the argument rather than ending it
sources: [svpg, ost]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Undefined decision rights are decided by volume.** When nobody owns a class of decision, the most persistent party wins by default and the outcome depends on who noticed rather than on what was right. → Assign a decider, consultees and an informed list for each class of decision.

**A meeting where everyone decides is a meeting that reconvenes.** Shared authority produces agreement in the room and no action after it, because no one has the mandate to resolve the first objection that arrives later. → Separate the decider from the consulted and name a tiebreaker where authority overlaps.

**A trigger turns escalation into procedure.** Escalating on frustration reads as politics and teaches people to wait for a crisis; escalating on a pre-agreed condition reads as the system working. → Define the condition, the threshold and the channel in advance.

**Expectations are three things, not one.** Committed, expected and hoped-for collapse into "it's coming", so the first slip spends trust that belonged only to the committed part. → Label which category each statement belongs to when you make it.

## What good looks like

Each class of decision names one decider, the people who must be consulted, and the people who are informed. Disagreement is resolved at that level rather than by whoever escalates hardest.

## How to

1. Write the decision rights down per class — scope, priority, pricing, architecture, launch — with a decider, consultees and an informed list. Undefined rights are decided by volume.
2. Separate the decider from the consulted. A meeting where everyone decides is a meeting where nothing is decided, and it will reconvene next week.
3. Set expectations with a shape rather than a promise: what is committed, what is expected, what is hoped for. Collapsing all three into "it's coming" spends trust at the first slip.
4. Define escalation triggers in advance: a missed dependency, scope beyond appetite, a date at risk by more than a week. A trigger turns escalation from politics into procedure.
5. Deliver bad news early, in the channel where the commitment was made. Late bad news costs more than the delay it describes.
6. Keep one artefact of record — the roadmap, the decision log — so alignment has a referent rather than a memory of a meeting.
7. Say no with the trade-off attached: "yes to this means not that, this quarter". A refusal without the trade-off reads as unwillingness rather than as prioritisation.

## Worked example

```
decision      scope of v2          decider: CPO
consulted     sales, support       informed: exec team
trigger       scope > 6 weeks      escalate to CPO within 48h
```

## Variations

- **Sales-led organisations** need a named product decider with authority over commitments, or the roadmap becomes a list of deals.
- **Matrixed organisations** create two deciders by accident; naming a tiebreaker is cheaper than a steering committee.
- **Board or investor stakeholders** need a cadence and a format, not ad-hoc updates during a crisis.
- **Cross-team dependencies** need a written agreement with a date, not a Slack thread that everyone remembers differently.

## Where this bends

Assumes a decider exists to be named. In a consensus organisation the authority is genuinely distributed;
naming a decider moves the disagreement into the meeting that appointed them. `svpg`

## Signals you got it wrong

- Every decision requires a meeting with eleven people.
- Two teams each believe they own the same decision.
- Escalation happens after the deadline, not at the trigger.
- A commitment made in a sales call that the product team hears about later.
- A "no" delivered as silence, and the requester assuming yes.
