---
id: journeys
component: journeys
domain: ux
summary: Map the whole task across touchpoints, including the parts you do not own.
load_when: A step works in isolation but the whole task fails, or work spans teams — "people drop off halfway through".
bends_when: the journey leaves your product — the touchpoint you do not own is where the drop-off is, and mapping it changes nothing you control
sources: [nng-heuristics]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**The journey begins at the user's goal, which may start in an inbox.** Defining it at your login screen guarantees the map omits the entry point and the handoffs where most of the elapsed time sits. → Start from the goal and mark every touchpoint, including those you do not own.

**A touchpoint you do not own is still part of the experience.** The carrier's tracking page or the support queue generates the drop-off and the tickets, but no team can redesign it by editing your product. → Mark ownership on the map and treat unowned touchpoints as metrics to influence rather than surfaces to fix.

**A journey map without numbers is a storyboard.** Stages and moments describe what might happen; drop-off rates and ticket counts say where it actually breaks and which moment is worth a decision. → Put evidence at each stage and keep the map to one decision.

**A service blueprint is a different instrument.** When the fix requires more than one team, the user's experience alone does not show who owns the failing step. → Add lanes for systems and owners when the change crosses teams.

## What good looks like

One map from the user's goal to its outcome, showing every touchpoint — including email, support, and
the parts handled by another team — with the moments where people drop out or get stuck marked on it.

## How to

1. **Start from the goal, not the product.** The journey is "get a repeat order placed", which may
   begin in an inbox and end in an invoice. Your app is one box on the map.
2. **Mark the touchpoints you do not own.** A confirmation email, a support call, a PDF invoice. Most
   journey failures happen at a handoff between systems.
3. **Put the evidence on it.** Drop-off rates, ticket counts, and quotes at each stage. A journey map
   without numbers is a storyboard.
4. **Name the moments, not the stages.** "They cannot tell if the order went through" is a moment;
   "Consideration" is a stage nobody recognises.
5. **Distinguish the journey from the blueprint.** A journey map is the user's experience; a service
   blueprint adds the internal systems and owners behind each step. Use the second when the fix requires
   more than one team.
6. **Keep it to one page and one decision.** A map that tries to show every segment decides nothing.

## Worked example

```
Goal: place next week's order

  Mon 08:40  opens last week's confirmation email     (email, not owned)
  Mon 08:45  clicks through, lands on order history   (app)
  Mon 08:52  cannot find "repeat"                     (app)  <- drop-off
  Mon 09:05  emails support                           (support) <- 31 t/mo
  Mon 11:30  support re-enters the order              (internal tool)

Evidence: 6 of 22 accounts, 31 tickets/6mo, median 2h50m to
complete, 1 of 3 steps outside the product.
```

The map says the fix is not in the orders page alone — the email is the entry point, and it is the
cheapest place to put the repeat action.

## Variations

- **B2B with a buyer and a user** — two journeys that intersect at approval. Mapping only the user's
  hides the wait that dominates the elapsed time.
- **Support-led** — the ticket is a touchpoint with a queue time that is part of the experience, even
  though no designer owns it.
- **Onboarding** — the first journey is the one with the highest drop-off and the least instrumentation.
  Instrument it before mapping it.
- **Service blueprint** — add lanes for systems and owners when the fix crosses teams. The lanes are
  what turn a map into a plan.

## Where this bends

Assumes the touchpoints are yours. The drop-off is usually in the part you do not own, which no team can fix. `nng-heuristics`

## Signals you got it wrong

- The map starts at your login screen.
- No numbers on it.
- Every stage is a noun from your funnel report.
- The recommended fix is entirely inside the product, for a journey that is not.
