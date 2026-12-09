---
id: search-strategy
component: search-strategy
domain: technical-research
summary: Restate the question as something a source could settle, then stop when three independent sources agree.
load_when: Starting research into an unfamiliar area — "I've read twelve articles and I still don't know what's true".
bends_when: the question has no source that could settle it — three agreeing sources are three restatements of the same press release
sources: [sift, icmje]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A question a source could settle is a different object from a vague concern.** "Is X good" has no endpoint; "what does X cost" does. → Restate the question before searching.

**A stopping rule is what prevents infinite research.** Without one, search continues until exhaustion rather than until an answer. → Stop when a primary source states it or three independent origins agree.

**Agreement is not evidence when one body controls the record.** Three pages can be three restatements of a single statement. → Group sources by origin before counting them.

## What good looks like

The question is broken into sub-questions, each answerable by one or two sources, each with a place to look. The search ends on a stated condition rather than on exhaustion.

## How to

1. Restate the question before searching: what would count as an answer, and what would make that answer wrong. A vague question produces a vague search and a confident, useless summary.
2. Decompose into sub-questions small enough to settle. "Is X good" splits into what X does, what it costs, where it fails, and who uses it in production.
3. Choose the place by the kind of claim: specifications for what a standard requires, issue trackers for current behaviour, practitioner writing for technique, papers for measured effects.
4. Use SIFT — stop, investigate the source, find better coverage, trace the claim to its origin. Most bad answers come from a secondary source summarising a primary one badly.
5. Write queries in the vocabulary of the source, not your own. Specifications say "idempotent"; blog posts say "safe to retry"; the two return different worlds.
6. Set a stopping rule: three independent sources agreeing, or a primary source stating it directly. Searching until certainty is infinite is how a task consumes a week.
7. Record what you looked for and did not find. The absence is a finding, and it stops the next person repeating the search.

## Worked example

```
question   does the queue guarantee ordering after a retry?
sub-q      spec wording · retry behaviour · failure reports
where      spec · changelog · issue tracker
stop       spec states it, or two independent failure reports agree
```

## Variations

- **Code questions** resolve fastest in the source and the issue tracker; blog posts are usually written against an older version.
- **Market questions** need primary data (filings, pricing pages) more than commentary about them.
- **Contested questions** need the strongest version of each side, which means reading the argument you expect to disagree with.
- **Time-boxed research** should record the box, so the reader knows how hard anyone looked.

## Where this bends

Assumes sources can disagree in public. Where one body controls the record, three agreeing sources are three
restatements of the same statement, and the agreement is not evidence. `sift`

## Signals you got it wrong

- Twelve sources that all cite the same original post.
- A search that stopped when the first page agreed with the hypothesis.
- No record of what was checked, so the next person starts again.
- Sources read for conclusions and not for method.
- A question answered that nobody asked.
