---
id: plain-language
component: plain-language
domain: language
summary: Short sentences, active verbs, and the reader's word instead of the department's.
load_when: Rewriting text that people find hard to follow — "readability says grade 14 and users say they don't understand it".
bends_when: the word is a term of art — the plain substitute is a different and wrong claim, and the fix is to define it, not replace it
sources: [plainlanguage, google-style, strunk, purdue-owl, total-annarchy]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Comprehension fails at the subject and the verb, not at sentence length.** Long sentences hide the actor behind clauses, so the reader loses who did what. → Keep sentences short enough that actor and action stay adjacent.

**Active voice is an attribution of responsibility.** "The change was approved" removes the approver, which is the part a reader needs when the decision is questioned. → Name the actor on every action that matters.

**A term of art is a compressed definition.** Swapping "idempotent" for a plainer word asserts something different, because the technical word carries conditions the substitute does not. → Define it at first use in the same clause and then keep it.

**A nominalisation is a verb wearing a noun's clothes.** "Make a decision" drops the actor and the tense without adding information. → Unpack the noun back into a verb.

**Plainness is the removal of unnecessary difficulty, not of technical vocabulary.** The words the audience searches for are part of the comprehension contract. → Keep those terms and test with a reader outside the team.

## What good looks like

A reader with the domain knowledge but no patience understands it once. Sentences are short, verbs are active, and jargon is either replaced or defined at first use.

## How to

1. Keep sentences under about 25 words. Length is not the problem in itself — long sentences hide the subject and the verb, and that is where comprehension fails.
2. Prefer active voice with a named actor: "the reviewer approves the change" rather than "the change is approved by the reviewer".
3. Use the reader's word. Where the technical term is required, define it in the same clause rather than in a footnote.
4. One idea per paragraph, carried by the first sentence. A paragraph whose point arrives at the end is read twice or not at all.
5. Unpack nominalisations: "make a decision" → "decide", "provide assistance" → "help". They add words and remove the verb.
6. Keep the terms the audience searches for. Plain language is not the avoidance of technical vocabulary; it is the avoidance of unnecessary difficulty.
7. Test with a reader outside the team. Comprehension failures are invisible to the person who wrote the sentence.

## Worked example

```
×  Utilisation of the new interface may be facilitated by…
✓  The new interface helps you…
```

## Variations

- **Legal and regulated text** has fixed wording; keep it in one block and translate around it rather than rewriting it.
- **Procedures** benefit from controlled language, which is a different and stricter standard — see `language/instruction-english`.
- **Marketing** tolerates more rhythm and less plainness; the comprehension test still applies to the claim.
- **Non-native readers** need shorter sentences and fewer idioms, which is the same rule applied harder.

## Where this bends

Assumes a general reader. Where the word is a term of art — "indemnity", "idempotent" — the plain substitute is a
different and wrong claim, and the fix is to define the term rather than replace it. `plainlanguage`

## Signals you got it wrong

- A readability score used as the only measure, and the meaning lost in the rewrite.
- Every sentence shortened to eight words, so the document has no argument.
- Jargon replaced with a vaguer word ("solution", "platform") that means less.
- Passive voice throughout, so nobody is responsible for anything.
- A definition in a glossary that the reader never opens.
