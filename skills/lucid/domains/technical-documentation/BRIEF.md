---
name: technical-documentation
scope: Writing and structuring docs: which form, what voice, how it stays true.
description: |
  How-to guidance for technical writing: choosing between the four documentation forms, voice
  and style rules, laying out a doc set so a goal is reachable, writing reference that is
  complete and scannable, and keeping docs from drifting away from the code. Use when writing
  or restructuring a README, a guide, reference, a runbook, or an error catalogue.
---

# Technical Documentation

Five guides. Search, then read the one that matches.

```sh
lucid search "which kind of doc is this" --domain technical-documentation
lucid retrieve technical-documentation/forms
```

Diátaxis names four forms from four reader needs — tutorial, how-to, reference, explanation — and its
value is that the form decides the structure. A page that has not been assigned a form becomes explanation
by default, which is the form nobody finishes.

Style rules here are the developer-doc ones: second person, present tense, sentence case, numbers instead
of adjectives. Marketing voice belongs in `content-marketing`; a citation list belongs to the
`citation-manager` skill.
