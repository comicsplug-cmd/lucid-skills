---
id: microcopy
component: microcopy
domain: copywriting
summary: Name the object and the consequence in every label, error and empty state.
load_when: Writing interface text — "the error just says something went wrong".
bends_when: the failure is a system error — a friendly voice reads as evasion, and the message has to say what is broken
sources: [mailchimp-style, plainlanguage, copyhackers]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Interface text is the whole explanation of state.** The system knows what happened and the user sees only the label, so a label that describes the interface rather than the outcome leaves them to guess. → Name the object and the result in every label.

**An error is three questions, not one.** The user needs to know what happened, why, and what to do; an answer to only the first sends them back to guesswork. → Put all three in one sentence.

**A confirmation without a count gives nothing to check.** "Are you sure?" asks for certainty about an unknown object, so the user can only guess at what they are agreeing to. → Name the object and the number being affected.

**On failure, warmth reads as concealment.** A cheerful tone while the system is broken suggests the message is managing feelings rather than reporting facts. → State the break plainly and keep the register even.

## What good looks like

Every label names what it does, every error says what happened and what to do next, and every empty state explains how it will fill. A reader never has to guess what a button will do to their data.

## How to

1. Label by outcome: "Save changes", not "Submit". The button states what happens after the click, in the user's terms.
2. Write an error in three parts — what happened, why, what to do — in one sentence: "Card declined. Your bank rejected the charge. Try another card."
3. Empty states say what would be here and name the one action that creates it. An empty table with no copy looks broken.
4. Confirmations name the object and the count: "Delete 3 invoices?" rather than "Are you sure?". The second gives the user nothing to check against.
5. Keep one voice across success, error and empty. Most products are warm on success and robotic on failure, which is the moment the voice matters most.
6. Make the destructive button the specific verb — "Delete", not "OK". It is the last place a mistake can be caught.
7. Test with the longest realistic value. A forty-character organisation name in a button breaks the layout and the sentence at the same time.

## Worked example

```
×  An error occurred.           ✓  We couldn't save your draft. You're offline.
×  Submit                       ✓  Send invoice
×  No data                      ✓  No invoices yet. Create one to get paid.
×  Are you sure?                ✓  Delete this webhook? Deliveries stop immediately.
```

Same interface, four fewer questions in the reader's head.

## Variations

- **Regulated wording** (financial, medical) is fixed by compliance; keep it in one component so the rest of the interface does not inherit the tone.
- **Localisation** changes length: German runs long, Chinese short. Leave room, and never bake a word into an icon.
- **Voice by context**: playful in an empty state, plain in a payment failure. One brand voice, different registers.
- **System messages** surfaced from an API need rewriting for the user; a stack trace is not an error message.

## Where this bends

Assumes the system is working. On a system error a friendly voice reads as evasion, and the message has to say what is broken. `mailchimp-style`

## Signals you got it wrong

- "An error occurred" with no object, no cause and no next step.
- A primary button labelled "Submit".
- An empty state that says "No data".
- Exclamation marks in an error message.
- A confirmation dialog whose two buttons are "OK" and "Cancel", where neither says what it does.
