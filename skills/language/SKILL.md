---
name: language
description: |
  Search tool for Language and writing quality. MANDATORY: run FIRST for any writing-quality task, before writing
  code or answering from memory. Trigger immediately for: tone, register, rewrite this, too wordy, ambiguous sentence,
  active voice, precision, voice guide, is this clear, review my writing, plain language, consistency of style,
  system prompt, prompt template, instruction wording, requirement wording, MUST SHOULD MAY, controlled language.
  Do not trigger for: documentation structure, marketing copy, headlines, choosing a programming language.
---

# Language

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "register formality of this document" --domain language
```

`components.tsv` lists what this domain covers, one row per component. Name the component the
task is in, and pass it with `--component`: a component is a filing cabinet inside this skill, not a
skill of its own, so the search still runs in the domain you already loaded. `lucid components
<domain>` prints which components have a guide and which are still empty.

Two to five words, naming the technique rather than the situation. The hits carry the guide in
the id, so the search routes as well as retrieves.

When the request arrived as a symptom rather than a technique — "it charged my customer twice" —
run `lucid symptoms "<the symptom>"` first. It matches only the guides' trigger conditions, so it
is precise, and it is the only search that works before the mechanism has a name.

### 2. Retrieve

```sh
lucid retrieve language/precision#how-to
```

A section, not a whole guide — a tenth of the cost and usually the answer. Drop the `#section`
to read the whole guide.

### 3. Verify and apply

Check the result against the source it cites before shipping. If the guide's `recheck_by` date
has passed, treat the version-specific claim as unconfirmed.

## Version notes

The source material here changes slowly. Plain-language guidance is a US federal standard (Plain Writing Act 2010) and now lives at digital.gov rather than plainlanguage.gov. Strunk is useful for concision and dated on examples, which is why the guides use product examples instead.

ASD-STE100 is a controlled language, not a style guide: Issue 9 (Jan 2025) carries ~53 rules and ~900 approved words. Cite the rules, not the dictionary — the vocabulary is aerospace maintenance. RFC 2119 and RFC 8174 are the normative vocabulary for requirements, and RFC 8174 is the reason only uppercase keywords count.

## Boundaries

Out of scope here: which form a document should take is `technical-documentation`; promotional copy is `copywriting`; choosing a programming language or toolchain is not covered by this domain.

Instruction-writing splits at the contract, not the sentence: this domain owns how to say a constraint so it has one reading, and `ai-engineering` owns what to ask for and how to validate the answer. A prompt's output schema is `ai-engineering/structured-output`; its wording is here.
