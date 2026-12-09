---
id: usability
component: usability
domain: ux
summary: A task, five people, and a severity rating — not a demo and a vote.
load_when: Evaluating a design, or a test produced findings nobody acted on — "people can't use it".
bends_when: the task is the product's only task — a five-person test of a single-screen tool measures the tester's familiarity, not the design
sources: [nng-5users, nng-severity]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**A task that names a control tests obedience.** "Click Repeat" tells the participant the answer, so success measures whether they followed an instruction rather than whether the design communicates. → Write the task as a goal and let the participant find the route.

**Silence is the instrument.** Explaining, prompting or defending turns the session into a demo and removes the evidence of where the design failed on its own. → Say nothing while they work and record what they actually did.

**An observation is data; an interpretation is an argument.** "Clicked Settings twice, then used search" can be checked; "was confused by the navigation" can be disputed in the meeting that decides whether to fix it. → Write observed behaviour and attach a severity separately.

**Five people measure the design only when the task is unfamiliar.** On a single-screen tool used by experts, the same five are measuring their own familiarity and finding vocabulary problems rather than learnability. → Change the participants or the task when the product has only one thing to do.

## What good looks like

Participants attempt a realistic task unaided, the failures are written as observed behaviour, and each
carries a severity so the list can be ordered. The output is a short list of fixes, not a report.

## How to

1. **Write the task as a goal, not a route.** "Order last week's set again" — not "click Repeat". The
   moment the task names a control, you are testing obedience.
2. **Test five per round.** Each participant surfaces about 31% of the problems, so five find roughly
   85% of those in that round. Fifteen finds nearly all of them, but three rounds of five is better
   use of the same budget because it includes fixing and retesting.
3. **Say nothing while they work.** Silence is the instrument. Prompting, explaining, or defending turns
   the session into a usability demo, which confirms the design.
4. **Write observations, not interpretations.** "Clicked Settings twice, then used search" is data.
   "Was confused by the navigation" is your inference, and it will be argued with.
5. **Rate severity 0–4.** 0 not a problem, 1 cosmetic, 2 minor, 3 major, 4 catastrophe. Without a
   rating, every finding has equal weight and the list becomes unactionable.
6. **Report the task success rate.** Three of five completed unaided is a number that survives a
   meeting; "users found it confusing" does not.

## Worked example

```
Task      Repeat last week's order, then change one quantity.
Success   3/5 unaided, 1/5 with a hint, 1/5 failed.

Findings
  4  "Repeat" sits under a kebab menu; 3 participants never
     opened it.                            severity 3
  2  Quantity field accepts letters and only rejects on submit.
                                            severity 2
  1  Success toast covers the total.        severity 1
```

Finding 4 is the release blocker and the severity is what says so.

## Variations

- **Moderated vs unmoderated** — unmoderated scales to more participants and loses the follow-up
  question. Use it for breadth, moderated for the first round.
- **Remote** — screen share and think-aloud still work; the loss is reading the room, not the data.
- **Benchmarking** — for a comparable number over time you need far more than 5, and the same task
  wording every time. A 5-person round is not comparable to a 40-person one.
- **Expert review** — a heuristic pass is cheap and finds different problems. It is a supplement; it
  does not replace watching someone fail.

## Where this bends

Assumes the task is unfamiliar. On a single-screen tool, five users measure their familiarity with the domain,
and the findings are about vocabulary rather than about the design. `nng-5users`

## Signals you got it wrong

- Participants were walked to the feature.
- Every session ended with the participant saying it was nice.
- The findings have no severity and no counts.
- The same problems were found in the last round, unfixed.
