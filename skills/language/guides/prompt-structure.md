---
id: prompt-structure
component: prompt-structure
domain: language
summary: A prompt is a contract — role, task, constraints, output shape, and one example beat any number of adjectives.
load_when: Writing or repairing a system prompt, a task instruction, or a reusable prompt template — "how do I write a good prompt".
bends_when: the prompt is long and its constraints conflict — a later line overrides an earlier one without comment
sources: [anthropic-prompting, plainlanguage, asd-ste100, eugeneyan, purdue-owl]
verified: 2026-12-07
recheck_by: 2027-06-07
---

## Principles

**A prompt is a contract only while its shape is stable.** Model quality varies between runs; the output structure should not, so it has to be specified outside the prose. → State role, task, constraints and output as separate blocks with a schema.

**Delimiters are what separate instructions from material.** Without a boundary the model cannot tell quoted content from commands. → Fence the context and keep the task outside it.

**An example teaches a boundary, not a rule.** A pile of examples teaches the average of the cases, which blurs the edge the writer cares about. → Give one example per rule that is easy to get wrong.

**A checkable constraint is the only kind that holds.** "Be concise" has no failure condition, so it cannot be obeyed or violated consistently. → Write constraints as tests: at most 120 words, JSON with these fields.

**Position is part of the instruction in a long prompt.** The middle of a long context carries less weight, so a decisive constraint buried there can be overwritten by a later line. → Place the decisive constraint last and test with a hostile input.

## What good looks like

The prompt states who is acting, what to produce, what constrains it, and what the output looks like.
Two runs on the same input produce the same shape of answer, and swapping the model changes quality,
not the contract.

## How to

Order the blocks; each answers one question.

```
role         who is answering, and for whom
task         the one thing to produce
context      the material to work from, delimited
constraints  the rules that decide success
output       the exact shape: field list or schema
examples     one per rule that is easy to get wrong
```

1. **Put the task in one sentence.** If it needs two, you have two prompts and the model averages
   them.
2. **Delimit the context.** A fenced block or an XML tag separates instructions from material;
   without a boundary the model treats quoted content as instructions.
3. **Write constraints as checkable statements.** "Answer in at most 120 words" can be verified; "be
   concise" cannot.
4. **Specify the output shape before the examples.** A schema plus one filled instance removes most
   drift.
5. **Give one example per rule that is easy to get wrong.** Examples teach the boundary; a pile of
   examples teaches the average.
6. **Place the decisive constraint last.** Long prompts lose their middle, so first and last carry
   the most weight.
7. **Test with a hostile input.** An empty field, a contradictory instruction, an injection string.
   The failure tells you which constraint was doing the work.

## Worked example

```
Weak
  "Summarise these tickets, be helpful and accurate, keep
   it short."

Usable
  Role: support operations analyst.
  Task: summarise each ticket for a weekly review.
  Context: <tickets> … </tickets>
  Constraints: one sentence per ticket; name the product
    area; state whether it is resolved.
  Output: JSON array of {id, area, resolved, summary}.
  Example: {"id":"T-118","area":"billing","resolved":false,
            "summary":"Refund requested after a duplicate charge."}
```

The weak version is three adjectives and no contract; the usable one can be diffed between runs.

## Variations

- **Extraction** — lead with the schema. The material is the variable; the shape is the contract.
- **Classification** — the label set, a tie-break rule, and one example per genuinely ambiguous pair.
- **Agent and tool prompts** — add when to call a tool, when to stop, and what to do when a tool
  fails. Those three decide behaviour more than tone.
- **Not applicable**: brainstorming and divergent ideation, where a tight contract suppresses the
  variance that was the point.

## Where this bends

Assumes the model reads the whole contract. In a long context a later line overrides an earlier one. `anthropic-prompting`

## Signals you got it wrong

- The output format changes between runs.
- The model asks a question you thought you had answered.
- The prompt is mostly sentences that begin with a ban.
- Adding an example fixes it and deleting a paragraph does not — the prose was not carrying the
  contract.
