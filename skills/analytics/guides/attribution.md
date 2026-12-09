---
id: attribution
component: attribution
domain: analytics
summary: Attribution assigns credit; it does not measure cause. Keep the two questions separate.
load_when: Deciding which channel gets credit, or a dashboard and an experiment disagree — "which ad actually brought the sale".
bends_when: the channels overlap in time — every model assigns credit, none isolates cause, and only a holdout answers the causal question
sources: [ga4, kaushik-measurement]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**A model that distributes credit cannot measure a counterfactual.** Every attribution rule allocates the same observed conversions among the touches that were seen; the conversions that would have happened without a channel are absent from the data. → Keep the allocation view for bookkeeping and answer causal questions with a withheld slice.

**Two models are two assumptions over one dataset.** Last-click and data-driven read the same touches, so their agreement or disagreement says nothing about which is right. → State the model beside the number and settle causal disputes with an experiment rather than a model comparison.

**Late touchpoints collect credit for demand they did not create.** Retargeting and brand search arrive at the end of a journey, so any position-based rule over-credits them by construction. → Read their attributed lift as a property of the rule and value them on incremental outcomes.

**A window is part of the measurement, not its framing.** Seven days and twelve months observe different sets of touches, so one campaign has two numbers that are both correct. → Publish the window with the ROAS and choose it from the decision's time horizon.

**Unobserved behaviour leaves a gap that looks like a result.** Consent gaps and cross-device splits remove touches, and the model reallocates their credit to what remains visible. → Report coverage alongside the estimate and treat missing consent as missing data.

## What good looks like

An attributed view for bookkeeping and an incremental view for decisions, reported separately with their
limits stated. Nobody claims the last click caused the sale.

## How to

1. **State what the model does.** Last-click gives all credit to the final touch; data-driven models
   distribute it across observed touches. Both are rules for allocation, neither is a causal estimate.
2. **Never compare models to decide which is true.** They use the same data with different assumptions,
   so they cannot validate each other. A holdout can.
3. **Run a holdout for the causal question.** Withhold the channel from a random or geographic slice and
   compare outcomes. The difference is incrementality; it is usually lower than attributed conversions,
   especially for brand and retargeting.
4. **Expect retargeting and brand to look best under attribution.** They arrive late in the journey and
   collect credit for demand created elsewhere. That is a property of the model, not evidence that they
   caused the demand.
5. **Use different windows for different decisions.** A seven-day window suits a short purchase; a
   twelve-month B2B cycle needs a longer one, with fewer events to observe it.
6. **Report uncertainty.** Sample size, window, and model are stated next to the number. A single
   precision-looking percentage hides all three.

## Worked example

```
Dashboard  brand search: 840 attributed conversions, ROAS 6.1
Holdout    brand search off in 5% of regions for 4 weeks.
Result     61 conversions in those regions vs 78 predicted.
Incremental share ~78%; the rest were people who would have
searched anyway.

Decision   keep the spend, but the forecast uses the incremental
           number, not 840.
```

The campaign is not cancelled. It is just valued correctly.

## Variations

- **Multi-touch** — better allocation, same causal limitation. It is a more sophisticated rule, not a
  test.
- **Cross-device** — identity gaps shift credit to the device where the person signed in. That is a
  measurement artefact.
- **Offline and phone** — often untracked, so digital channels over-claim. Import the closed outcome
  where the business has it.
- **Privacy** — missing consent is not missing behaviour. Treat the modelled number as an estimate and
  show the coverage rate.

## Where this bends

Assumes credit is the question. Where channels overlap in time every model assigns credit and none isolates cause — only a holdout answers the causal one. `kaushik-measurement`

## Signals you got it wrong

- Two attribution models presented as competing measurements of the same thing.
- Retargeting credited with demand it clearly did not create.
- A holdout was never run and incrementality is asserted.
- The window is not stated next to the ROAS.
