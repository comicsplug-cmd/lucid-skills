---
name: code-review
scope: Reviewing a change, and getting one reviewed.
description: |
  How-to guidance for reviewing a change: what to look for and in what order, how to keep a
  change small enough to review, how to read a diff without reading every line, how to write
  a comment the author can act on, and how to submit a change so the review goes quickly. Use
  when reviewing a pull request, preparing one, or when reviews keep stalling.
---

# Code Review

Five guides. Search, then read the one that matches.

```sh
lucid search "how big should a pull request be" --domain code-review
lucid retrieve code-review/size
```

Google's guidance is the most concrete public description of the process: review design, functionality,
complexity, tests, naming, comments, style and documentation, in that order of consequence; 100 lines is
usually reasonable and 1000 usually too large, with file spread mattering as much as line count.

Reviewing is here. What the code should do is the domain it belongs to; whether it is correct is
`qa-testing`.
