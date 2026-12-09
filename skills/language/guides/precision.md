---
id: precision
component: precision
domain: language
summary: One word, one meaning; vague qualifiers are the main source of expensive misunderstanding.
load_when: A sentence can be read two ways, or a requirement keeps being reinterpreted — "people keep misreading this".
bends_when: the wording is quoted from a standard or a signed contract — normalising the term breaks the correspondence to the source
sources: [strunk, plainlanguage, purdue-owl, economist-style]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A qualifier is a claim with its threshold missing.** "Reasonably", "as appropriate" and "fast enough" let each reader supply their own number. → Replace the qualifier with a measurement or cut it.

**An abstraction hides the actor.** "An issue occurs in the payment flow" names no cause and no owner, while "the billing service rejects the request" names both. → Prefer the concrete noun and the acting verb.

**A modifier's meaning is decided by its neighbours.** "Only admins can export" and "admins can only export" are different contracts built from the same words. → Put the modifier next to the thing it modifies and read the sentence again.

**A word used in three senses is three terms sharing a spelling.** The reader cannot tell which definition applies, so they fall back on the most familiar one. → Define once, then choose a different word for the second meaning.

**Quoted text is evidence, not raw material.** When wording tracks a standard or a signed contract, its inconsistencies are part of what it refers to. → Record the correspondence in a note rather than normalising the quoted words.

## What good looks like

Nouns are specific, verbs carry the action, and qualifiers state a measurable condition. A reader can
paraphrase the sentence without asking what it meant.

## How to

1. **Cut qualifiers that do no work.** "Very", "quite", "somewhat", "reasonably", "as appropriate" —
   each either names a threshold or is noise. "Fast enough" becomes "under 200ms at the 75th percentile".
2. **Prefer concrete nouns to abstract ones.** "The billing service rejects the request" rather than
   "an issue occurs in the payment flow". An abstraction hides who or what acts.
3. **Use active voice where the actor matters.** "We rotated the key on Tuesday"; "the key was rotated"
   loses the actor, which is usually the part a reader needs in an incident or a spec.
4. **Put the modifier next to the thing it modifies.** "Only admins can export" and "Admins can only
   export" are different promises. Misplaced modifiers are not pedantry; they change contracts.
5. **Avoid nominalisations.** "We performed a migration of the database" is "we migrated the database".
   Turning verbs into nouns is how a sentence grows without gaining information.
6. **Define a term once, then use it once.** A word used in three senses in one document is three terms
   sharing a spelling. Pick a different word for the second meaning.

## Worked example

```
Before   "The system should reasonably handle a high volume of
          requests in a timely fashion where appropriate."
After    "The API returns within 200ms for 95% of reads at
          1,000 requests per second."

Before   "Admins can only export reports to CSV."
After    "Only admins can export reports, and exports are CSV."
```

The first rewrite replaces four qualifiers with two numbers. The second removes an ambiguity that
would have produced a support ticket.

## Variations

- **Specifications** — every modal has a defined meaning: must, should, and may are different promises.
  Write the definition into the document.
- **Incident reports** — times in UTC, actors named, facts separated from inference.
- **Legal and regulatory text** — precision comes from definition and scope, not from longer sentences.
  Define the term and then use only the term.
- **Code comments** — "this works around a bug" without a link is imprecise in the way that matters
  later. Name the bug and the version.

## Where this bends

Assumes you own the vocabulary. Where the text must track an external standard or a signed contract, its
inconsistencies are part of the text and normalising them breaks the correspondence. `economist-style`

## Signals you got it wrong

- A sentence contains three or more qualifiers.
- Two readers give different paraphrases.
- The actor is missing from a sentence that describes a decision.
- A requirement contains "etc." or "as appropriate".
