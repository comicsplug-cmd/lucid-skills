---
id: ambiguity
component: ambiguity
domain: language
summary: Most ambiguity is referential — find what "it", "this", and "the system" point at.
load_when: A requirement is read two ways, a spec is argued over, or one instruction produces different behaviour on different runs — "they did the opposite of what I meant".
bends_when: the ambiguity is structural, not referential — the scope of 'all' or a trailing modifier survives every pronoun fix
sources: [asd-ste100, plainlanguage, purdue-owl]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A pronoun is a pointer, and a pointer needs one target.** "It" resolves against every noun in reach, and the reader picks the nearest plausible one rather than the one you meant. → Repeat the noun; one word costs less than a meeting.

**A quantifier without a stated domain borrows the reader's.** "All users can export" is read against whatever set the reader has in mind, which is rarely yours. → Attach the scope — tenant, workspace, product — to every all, every, and any.

**A comparative is a measurement with its reference point removed.** "Faster" supplies no operand, so each reader fills in their own baseline and calls it a fact. → State the baseline and the figure: "40% faster than the previous release".

**Negation and exception take the nearest phrase they can attach to.** Moving "only" across a verb changes the promise while leaving every other word in place. → Keep one negation per sentence, and expand "unless" into if/then so the unknown case appears.

**A table holds alternatives that a sentence must choose between.** "Admin or billing" has two readings, and prose can state only one without becoming a paragraph. → When a rule contains and/or, write the rows instead.

## What good looks like

Every pronoun has one antecedent, every quantifier has a stated scope, every comparative has a
baseline, and every negation covers a known span. A second reader paraphrases the sentence the same
way the first one did.

## How to

1. **Name the antecedent.** "The service retries the call when the queue rejects it" — is "it" the
   call or the queue? Repeating the noun costs a word and saves a meeting.
2. **Scope every quantifier.** "All users can export" — all users of the tenant, the workspace, or the
   product? Attach the scope: "all users in the tenant".
3. **Give comparatives a baseline.** "Faster", "smaller", "more reliable" are measurements with no
   reference point. "40% faster than the previous release" is a claim; "faster" is a mood.
4. **Resolve `and/or` into a table.** "Users with admin or billing roles can export" — both roles, or
   either? A two-row table is shorter than the sentence it replaces.
5. **Keep one negation per sentence.** "Users cannot export unless they are admins" has two negations
   and a condition; the reader resolves three things to recover one rule.
6. **Check what `only` attaches to.** "Only admins can export" and "admins can only export" are
   different promises. Move it and read the sentence again.
7. **Expand `unless` into if/then.** "X unless Y" is "if not Y then X", and writing it that way
   exposes the case where Y is unknown.

## Worked example

```
Ambiguous  "Users can export reports only if they are admins
            or have the billing role, and it must be fast."

Resolved   "A user in the admin role or the billing role can
            export a report.
            Export returns within 2 seconds at p95.
            Every other user receives 403."

Three sentences, three testable rules, no pronoun.
```

## Variations

- **Legal and policy** — define the term once, then use only that term. A synonym is a new term with
  no definition behind it.
- **UI copy** — "Delete" and "Remove" are different promises to a user; one word per consequence.
- **Code comments** — "it" in a comment usually points at the receiver, and readers guess wrong; name
  the type.
- **Not applicable**: literary and brand prose, where a second reading is the intended effect.

## Where this bends

Assumes ambiguity is referential. Attachment and scope ambiguity — "all users must confirm before deleting",
"we only ship on Friday" — has no missing referent to find; the sentence is rewritten or made a table. `asd-ste100`

## Signals you got it wrong

- Two readers paraphrase the sentence differently and both are defensible.
- A bug report says "it does not work" and the engineer cannot tell what "it" is.
- A test asserts behaviour the specification never stated.
- The sentence contains "and/or".
