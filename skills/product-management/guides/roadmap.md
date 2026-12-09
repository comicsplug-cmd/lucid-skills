---
id: roadmap
component: roadmap
domain: product-management
summary: Commit to outcomes on a horizon, and keep the near term the only part with dates.
load_when: Building or defending a roadmap — "sales wants a date and we don't have one".
bends_when: sales needs a date to close a deal — the undated horizon is replaced by a promised date nobody owns
sources: [shape-up, ost, rice]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Precision is a promise whether or not you meant it.** A date on a horizon item is read as a commitment by whoever needs it to close a deal, and the team that did not choose it still owns the credibility when it slips. → Give each horizon its own precision and say which dates are promises.

**A commitment made before shaping is a guess with a date.** Without appetite, rabbit holes and no-gos, there is no evidence the item fits the time assigned to it. → Shape the next term before moving it into the committed one.

**An outcome survives a change of solution; a feature does not.** "Build a wizard" is falsified the moment the wizard is replaced, while "reduce time to first invoice" still describes the job. → Write each item as the behaviour it exists to change.

**A roadmap with no exclusions says nothing about capacity.** Everything appears possible, so every new request can be added without a trade being named and the plan stops being a constraint. → Publish what is not being done and why alongside what is.

## What good looks like

The roadmap has three horizons with different precision: a committed near term, a shaped next term, and a direction beyond that. Every item names the outcome it serves, and changing the plan is a normal event with a stated reason.

## How to

1. Split the horizon by confidence, not by quarter. Next six weeks committed, next quarter shaped but undated, beyond that a direction with no items.
2. Write each item as an outcome, not a feature: "reduce time-to-first-invoice" survives a change of solution; "build a wizard" does not.
3. Shape the next term before committing it — appetite, rough solution, rabbit holes, no-gos. A commitment made before shaping is a guess with a date on it.
4. Keep one prioritisation method and apply it consistently. RICE, opportunity scoring or appetite all work; switching methods per debate does not.
5. Say what is not being done, and why. A roadmap with no exclusions communicates nothing about capacity.
6. Communicate change in the same channel the commitment was made in, with the reason. Silent re-dating is what turns a roadmap into a rumour.
7. Review against outcomes, not against delivery dates. A roadmap that is 100% delivered and 0% effective was a schedule, not a plan.

## Worked example

```
now     activate new accounts (6 weeks, committed)
next    reduce support load — shaped, not dated
later   direction: self-serve onboarding
not     mobile app (no owner, no appetite)
```

## Variations

- **Sales-driven roadmaps** need a separate commitment track with named customers and contractual dates; mixing it with product bets corrupts both.
- **Now/next/later** is the simplest honest format and the hardest to keep honest under pressure.
- **Opportunity solution trees** replace a list with a map from outcome to opportunity to solution, which makes the reasoning reviewable.
- **Public roadmaps** trade accountability for the obligation to explain every change; useful for developer products, painful for enterprise sales.

## Where this bends

Assumes the organisation can hold an undated horizon. A deal in progress extracts a date, and the date quoted
is not the one the team chose; the roadmap then functions as a contract. `shape-up`

## Signals you got it wrong

- A twelve-month roadmap with dates and feature names.
- Items that are solutions with no outcome attached.
- Priorities that change weekly with no record of why.
- Every quarter delivered, and the metric unchanged.
- Two roadmaps — one for sales and one for the team — that disagree.
