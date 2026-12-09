---
id: voice
component: voice
domain: language
summary: Voice is a set of measurable choices, not an adjective on a brand deck.
load_when: Defining a voice, or a document sounds like it was written by someone else — "it doesn't sound like us".
bends_when: the surface is an error, a legal notice, or a failure state — the brand voice is the wrong instrument and consistency becomes a liability
sources: [google-style, strunk, total-annarchy]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**Voice is a set of choices that can be copied, not a mood.** Two writers can reproduce variables; they cannot reproduce an adjective. → Specify person, tense, length range, contractions and humour as variables.

**Prohibitions are what make a voice testable.** A positive description admits a wide range of outputs, while a banned word gives a reviewer something concrete to reject. → State the exclusions and give one good and bad example per variable.

**A voice must survive the reader's worst moment.** An error message is read in annoyance or fear, where the marketing register reads as flippancy. → Define the voice per surface, with no humour in error, billing or security copy.

**"Simply" and "just" are claims about difficulty, not about the step.** Placed before a hard step they tell the reader they are at fault for struggling. → Cut difficulty adjectives from instructions.

**Voice without an owner decays by negotiation.** Every review becomes a fresh decision when no one holds the variable list. → Give one person the deciding vote on changes.

## What good looks like

Voice is specified as variables — person, tense, sentence length, contraction use, humour, and what it
never does — so two writers can produce text that reads as one author.

## How to

1. **Write the variables, not the mood board.** "Direct, second person, present tense, contractions yes,
   no humour in error states" is usable. "Friendly and bold" is not.
2. **Set the person and tense.** Instructions: second person, present tense, imperative. Reference:
   third person, present tense, no imperative. Mixing the two is the most common voice drift.
3. **Decide the sentence-length range.** Short sentences for instructions and alerts; medium for
   explanation. A fixed 12-word rule produces choppy text; a range with a reason survives.
4. **State the prohibitions.** What voice never does — no exclamation marks, no jokes about failure, no
   "simply" or "just" before a hard step. Prohibitions are what make a voice testable.
5. **Give two examples per variable.** One good, one bad, from the product's own text. Generic examples
   are ignored.
6. **Choose one owner.** Voice changes need one decision maker, or every review becomes a negotiation.

## Worked example

```
Voice variables
  person          second for instructions, first for status
  tense           present; past only for incident timelines
  contractions    yes, except in legal copy
  sentence length 8-24 words for prose; 4-12 for steps
  humour          none in error, billing, or security messages
  banned          "simply", "just", "easy", "effortless"

Test: two writers draft the same error message; a third cannot
tell which wrote which. That is the standard.
```

The banned list is the part people remember. It removes the specific words that make instructions
feel blameful.

## Variations

- **Technical documentation** — Google's guide is a ready-made set of variables and is a safer starting
  point than inventing one.
- **Support** — voice must survive an annoyed reader. Apologise for the situation, not for the company's
  existence, and never make the reader repeat information.
- **Developer-facing** — Dry, precise, and example-led. Enthusiasm reads as marketing.
- **Multi-product** — one voice per product family. A suite with four voices reads like four companies.

## Where this bends

Assumes one voice across the product. An error message and a terms-of-service clause are read in different
states, and a voice that works in marketing reads as flippant in a failure. `total-annarchy`

## Signals you got it wrong

- The voice guide is three adjectives.
- Two writers cannot produce the same voice from it.
- The voice guide has no prohibitions.
- "Easy" or "simply" appears before a step with eleven substeps.
