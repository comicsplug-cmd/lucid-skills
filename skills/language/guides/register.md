---
id: register
component: register
domain: language
summary: Choose the level of formality deliberately, then hold it across the whole document.
load_when: Editing a piece that sounds wrong but you cannot say why — "this sounds off and I can't say why".
bends_when: the document is assembled from several teams or translated — the register arrives per section, and holding it means rewriting text you did not write
sources: [plainlanguage, google-style, economist-style, purdue-owl]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**Register follows the reader's moment, not the brand's self-image.** The same fact needs plain brevity in an outage and qualifying clauses in a legal definition. → Name the reader and their state before choosing person and formality.

**Person is a claim about who is speaking.** "One should now click" and "you need to click" assign the instruction to different sources, so a change of person reads as a change of author. → Pick one person per document and read the joins where sections change hands.

**Formality is read as distance.** "Please be advised that" says nothing "we know" does not, but it changes the relationship. → Match the verbs to the consequence and cut the filler.

**Warmth that outruns the consequence destroys trust.** Enthusiasm in a billing or safety message tells the reader the writer is not taking the situation seriously. → Make warmth accuracy plus respect for the reader's time.

**Register drifts at boundaries, not in sentences.** A new writer, template or translation takes over at section joins. → Check the joins rather than polishing the prose.

## What good looks like

The register matches the reader and the situation — a runbook is direct, an incident report is precise
and neutral, a customer apology is warm without being effusive — and it does not shift halfway through.

## How to

1. **Name the reader and the moment.** Who reads this, in what state of mind, with what already known.
   Register follows from that, not from the brand's idea of its voice.
2. **Pick the person and hold it.** First person for a personal account, second person for instructions,
   third person for a record of what happened. "One should now click…" inside a how-to is a register
   slip, not a stylistic choice.
3. **Match formality to consequence.** An outage notice needs plain, short, unadorned sentences. A legal
   definition needs precision and longer qualifying clauses. Both are correct in their place.
4. **Watch the register of verbs.** "Please be advised that" and "kindly note" are formal filler that
   reads as distance. "We know" or "You need to" says the same thing with the relationship intact.
5. **Do not perform warmth.** Enthusiasm, exclamation marks, and emoji in a safety or billing message
   undermine trust. Warmth is accuracy plus respect for the reader's time.
6. **Check the transitions.** Register drifts most at section boundaries, where a new writer or a new
   template takes over. Read the joins.

## Worked example

```
Incident update, same facts:

Wrong   "We are excited to announce that services have been
         restored and we thank you for your patience! 🙏"
Wrong   "It has been determined that service availability was
         degraded between 09:12 and 10:40 UTC."
Right   "We restored service at 10:40 UTC. It was down for
         88 minutes. We're investigating the cause and will
         update this page by 16:00."
```

The right version is calm, specific, and promises a next update. That is what the moment requires.

## Variations

- **Error messages** — plain and non-blaming. The reader is already annoyed; wit is an insult.
- **Code comments** — terse and technical; the register of a design document is too loose there.
- **Customer email** — second person, contractions, short sentences. Formal third person reads as a
  circular.
- **Public statements** — neutral and dated. Adjectives invite argument; facts do not.

## Where this bends

Assumes one author controls the register. A document assembled from several teams, or translated, inherits a
register per section; consistency then costs a rewrite of text whose author is not in the room. `google-style`

## Signals you got it wrong

- A document switches between "you", "one", and "we" without reason.
- A serious message contains an exclamation mark.
- The tone is friendlier than the consequence warrants.
- The reader cannot tell who is speaking.
