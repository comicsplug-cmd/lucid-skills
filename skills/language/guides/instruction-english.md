---
id: instruction-english
component: instruction-english
domain: language
summary: Write instructions so that one reading is the only reading available.
load_when: Writing a prompt, a procedure step, or any instruction a model or a technician must execute without asking — "the AI does something different every time".
bends_when: the procedure branches — one action per sentence flattens a conditional into prose the reader has to re-read at the branch
sources: [asd-ste100, plainlanguage, anthropic-prompting, purdue-owl]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**An instruction is executable only where writer and reader resolve words the same way.** A controlled vocabulary is finite precisely so that this resolution is shared rather than guessed. → Fix the rule set and one word per meaning before writing the steps.

**A sentence with two verbs is two steps with an implicit order.** The reader supplies the missing order, which is where two careful readers diverge. → One instruction per sentence, imperative, with the actor named.

**Working memory holds about two clauses.** Past roughly twenty words the reader loses the first clause while parsing the second. → Keep steps short and put the condition before the action.

**A subordinate clause can hide a step from the count.** "After clicking Save" is an action inside a modifier, so neither writer nor reader counts it as a step. → Split -ing clauses into their own imperatives.

**A branch is a table, not a paragraph.** One-action-per-sentence prose makes the reader hold the condition while executing the action, which is exactly where conditional steps go wrong. → When steps branch, write the decision table and reserve prose for the linear parts.

## What good looks like

A reader who has never seen the system executes it the same way its author would, without a follow-up
question. The test is not elegance but whether two readers produce the same action.

## How to

**Choose the rule set first.** Three kinds of text look alike and take different rules:

| text | rule set |
|---|---|
| requirement to be verified | RFC 2119 — `language/normative-words` |
| procedure for a person | the rules below (ASD-STE100) |
| instruction for a model | the rules below + `language/prompt-structure` |

ASD-STE100 is a controlled language for maintenance docs: ~53 rules, ~900 approved words,
93% industry-neutral. Its syntax transfers; its vocabulary does not.

1. **One word, one meaning.** Pick the term for a thing and use only it. A word used in two senses is
   two terms sharing a spelling.
2. **One instruction per sentence.** Two verbs is two steps, and the reader decides which comes first.
3. **Imperative mood, named actor.** "Rotate the key" and "the operator rotates the key" both work;
   "the key should be rotated" leaves the actor inferred.
4. **Twenty words for a step, twenty-five for a description.** Past that the reader holds two
   clauses and loses the first.
5. **Conditions before actions.** "If the token has expired, request a new one" — not "request a new
   one, unless the token has expired", where the reader acts before learning the condition.
6. **Define a term once, at first use.** A definition arriving after two uses is too late.
7. **No `-ing` clause carrying a step.** "After clicking Save, reload" hides a step inside a
   subordinate clause. "Click Save. Reload the page." is two steps a reader can count.

## Worked example

```
Vague       "Handle errors appropriately and return the
             response in a timely manner."

Executable
  1. If the upstream call fails, return 502 with the
     upstream status in the body.
  2. Return within 200ms at the 95th percentile.
```

Two steps, two measurable conditions, no word to interpret.

## Variations

- **Prompts** — same rules, and they matter more: a model resolves ambiguity silently rather than
  asking. See `language/prompt-structure`.
- **API reference** — descriptive text, so the 25-word limit applies; the steps belong in a how-to.
- **Translation** — short sentences and one meaning per word translate without a glossary.
- **Not applicable**: brand copy, where a second reading is the product — a headline read two ways is
  doing its job.

## Where this bends

Assumes a linear procedure. Where steps branch, one action per sentence turns a decision table into a paragraph. `asd-ste100`

## Signals you got it wrong

- A reader asks "which one?" — the instruction had an unnamed branch.
- Two people execute it differently and both are reasonable.
- The text contains "etc.", "as appropriate", "properly", or "where necessary".
- A step contains "and" joining two verbs.
