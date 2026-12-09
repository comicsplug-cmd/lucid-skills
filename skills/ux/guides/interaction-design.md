---
id: interaction-design
component: interaction-design
domain: ux
summary: Every action gets feedback, every wait gets a state, and every error is recoverable.
load_when: Designing a flow, a form, or any multi-step interaction — "the form is confusing".
bends_when: the action cannot be undone — a destructive or financial operation needs a confirmation the reversible path does not
sources: [nng-heuristics, baymard-checkout]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**Every step has four states because every step can fail.** A design that defines idle and done only leaves the working state to double submission and the failed state to a cleared form. → Define idle, working, done and failed for each step before building it.

**Preventing an error is cheaper than explaining one.** A constrained input removes the wrong value before it exists, while a message can only describe a mistake already made. → Constrain the input wherever the valid set is known.

**Reversibility changes what the interface owes the user.** Where an action can be undone, the system can act first and offer a way back; where it cannot, that way back has to be replaced by a deliberate pause naming the consequence. → Confirm only where there is no undo, and make the confirmation state what will be lost.

**A form that clears on failure destroys the user's work.** Re-entering data is the most expensive failure in a long flow and the one people abandon at, because the cost is paid again on every retry. → Preserve input across failure and back navigation.

## What good looks like

The system always says what it is doing, the user can always get back, and the flow has been walked
through for the failure at every step rather than only the happy path.

## How to

1. **Design the four states per step.** Idle, working, done, failed. A step with no working state
   invites the double submit; a step with no failed state strands the user.
2. **Prevent the error before reporting it.** Constrain the input — a date picker over a free-text
   date, a disabled submit until required fields are valid. Error prevention beats a good error message.
3. **Make the error say what happened and what to do.** "Card declined — try another card" not "Error
   402". The message names the cause and the next action, in that order.
4. **Keep the user's work.** A failed submit that clears a form is a defect, and the most expensive one
   in a long flow. Preserve input across failure and across back navigation.
5. **Give an exit.** Cancel, back, undo. A modal with no escape is a trap; a destructive action with no
   undo needs a confirmation that names the consequence.
6. **Match the real world.** Order of steps, labels, and units should match how the task is done
   offline. This is where most "confusing" findings actually originate.
7. **Design checkout as decisions, not fields.** Baymard's 2026 benchmark found 56% of sites demand
   an account before confirmation, 48% show speed instead of a date, and 32% of participants missed a
   required field as a result.

## Worked example

```
Checkout, step 3 of 4: payment

idle      card form, submit enabled when valid
working   submit disabled, spinner in the button, form still visible
done      advance to review; the entered card is masked, not cleared
failed    inline message above the field it concerns, form intact,
          submit re-enabled, retry possible without re-entry

Back from step 4 returns to step 3 with the card still filled.
```

The last line gets skipped in design and reported in testing.

## Variations

- **Destructive actions** — confirm by naming the object and the consequence, and offer undo where the
  system can hold the deletion briefly. A generic "are you sure?" trains people to click through.
- **Long-running work** — progress with an estimate where it is honest, and a state that survives
  navigation. A spinner that resets when the user comes back reads as a failure.
- **Multi-step wizards** — save per step, show position, allow jumping back without losing forward
  data.
- **Native gestures** — a custom gesture competes with the platform's. Check it does not collide with
  back or the system bar before designing it.

## Where this bends

Assumes the action is reversible. A destructive or financial operation cannot offer undo, so the confirmation carries the consequence. `nng-heuristics`

## Signals you got it wrong

- Double submissions appear in the data.
- A form clears on error.
- The only way out of a dialog is to complete it.
- Error messages name a code rather than a cause.
