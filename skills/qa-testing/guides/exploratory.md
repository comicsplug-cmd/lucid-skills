---
id: exploratory
component: exploratory
domain: qa-testing
summary: Charter each session against a named risk, and let the output be findings and new tests rather than a verdict.
load_when: Scripted tests all pass and bugs still reach production — "we need to test the things we didn't think to script".
bends_when: the risk is not yet known — a charter written from ignorance tests the tester's assumptions, so the first pass has to be unstructured
sources: [ministryoftesting, fowler-testpyramid]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A charter is a bet about where the risk is.** It focuses attention and also blinds it to everything outside the sentence. → Record what the session did not look at as well as what it found.

**The output of exploration is knowledge, not a verdict.** Bugs, questions, and the tests that should have existed are durable; a "passed" is not. → Turn each finding into a regression test or the next charter.

**In an unfamiliar area the charter encodes the tester's guess.** The session then confirms exactly what it assumed, so the first pass has to stay open. → Explore without a charter before writing one.

## What good looks like

Time is aimed at a specific risk, bounded, and recorded. The session produces findings — bugs, questions, and the automated tests that should have existed — rather than a pass or fail.

## How to

1. Charter every session: a mission in one sentence ("probe the refund path for duplicate submissions"), a timebox of 60 to 90 minutes, and a deliverable.
2. Generate tests from heuristics rather than from the spec: boundaries, CRUD, interruption, concurrency, extreme data, time zones, permissions, and doing the same thing twice.
3. Vary the oracle. Ask what should happen, what should not happen, and what happens if it happens twice — the third question finds most of the real bugs.
4. Record as you go: timestamped notes, screenshots, exact steps and the data used. A finding you cannot reproduce is an anecdote.
5. Pair when the domain is unfamiliar. One person drives, the other takes notes and asks the question a new user would ask.
6. Feed the result back. Every confirmed bug becomes a regression test or a charter for the next session; otherwise the knowledge leaves with the tester.
7. Track coverage by charter per area, not by hours spent testing. "Twelve hours on billing" says nothing about what was probed.

## Worked example

```
charter   refund flow: duplicate submit, partial refund, currency change
timebox   90 min
found     2 bugs, 1 question, 3 new regression tests
```

The last line is the point: an exploratory session that produces no tests has not finished.

## Variations

- **Session-based test management** adds a debrief and coverage metrics across sessions, useful when several testers work the same area.
- **Bug bashes** trade depth for breadth across a team; they work best on a build with a known-good baseline.
- **Pairing with a developer** finds different bugs than pairing with another tester — the developer sees the mechanism, the tester sees the symptom.
- **Exploratory testing on an API** uses the same charters against the contract and the error paths, not the UI.

## Where this bends

Assumes the risk can be named in advance. In an unfamiliar area the charter encodes the tester's guess, so the
session confirms it; the first pass has to be open before charters are worth writing. `ministryoftesting`

## Signals you got it wrong

- "We did some exploratory testing" with no charter, no notes and no output.
- Sessions that only re-walk the happy path the scripted tests already cover.
- Bugs found and fixed, with no regression test added.
- Coverage reported as hours.
- The same person testing the same area for a year, with the same blind spots.
