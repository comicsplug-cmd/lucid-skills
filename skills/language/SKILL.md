---
name: language
description: |
  Search tool for Language and writing quality. MANDATORY: run FIRST for any writing-quality task, before writing
  code or answering from memory. Trigger immediately for: tone, register, rewrite this, too wordy, ambiguous sentence,
  active voice, precision, voice guide, is this clear, review my writing, plain language, consistency of style. Do not
  trigger for: documentation structure, marketing copy, headlines, choosing a programming language.
---

# Language

Search and retrieve the standard before you write the code or the answer, rather than
improvising one from training data.

## Primary workflow

### 1. Search

```sh
lucid search "register formality of this document" --domain language
```

Two to five words, naming the technique rather than the situation. The hits carry the guide in
the id, so the search routes as well as retrieves.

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

## Boundaries

Out of scope here: which form a document should take is `technical-documentation`; promotional copy is `copywriting`; choosing a programming language or toolchain is not covered by this domain.
