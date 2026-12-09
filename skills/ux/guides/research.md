---
id: research
component: research
domain: ux
summary: Ask about the last time it happened, and pick the sample size the method needs.
load_when: Planning interviews, or deciding how many people to talk to — "how many people do I need to ask".
bends_when: the population is small and specialised — five users are not five of the population you need, and the sample is a judgement not a formula
sources: [nng-5users, nng-cardsort]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**The method decides the number, not the other way round.** A usability round, a card sort and a survey surface different fractions of a problem with different confidence, so one sample size applied to all three is wrong for at least two. → Choose generative or evaluative first and size the sample for that method.

**Past behaviour is evidence; a future preference is politeness.** Ask someone what they would do and they agree with the feature you just described; ask what they last did and they must produce an incident. → Ask for the last occurrence and walk through it.

**A sample from a small specialised population is a judgement about who to ask.** Five drawn from two hundred specialists do not sample the population the way five drawn from millions do, so the result depends on which five you chose. → Say who was chosen and why, weight findings by the accounts represented, and report counts rather than percentages.

**People describe their circumstances reliably and their designs unreliably.** They know where the work broke and what they did about it but cannot specify a solution they have never used. → Keep the design decision and ask about the situation and the workaround.

## What good looks like

The method is chosen before the number, the questions ask about specific past behaviour, and the sample
size matches the method — 5 for a usability round, 15 for a card sort. Neither number is a rule for
"how many users is enough" in general.

## How to

1. **Decide generative or evaluative first.** Generative asks what people are trying to do; evaluative
   asks whether this design lets them. They need different questions and different sample sizes.
2. **Ask about the last time.** "When did you last do this? Walk me through it." Past behaviour is
   evidence; "would you use…" is politeness, and it produces agreement with whatever you described.
3. **Do not ask what they want.** People are good at describing their circumstances and bad at
   designing solutions. Ask about the circumstance and keep the design decision.
4. **Size the sample by method.** A usability round: 5 users finds ~85% of the problems in that round,
   because each user surfaces about 31% of them. A card sort: 15. A survey: enough for the subgroup you
   will report, not the total.
5. **Run more rounds, not a bigger round.** Three rounds of 5 beats one of 15, because the point is to
   fix and retest rather than to document.
6. **Split by behaviour, not by demographics.** Distinct groups of users need 3–4 each; the groups are
   defined by how differently they behave, not by age or job title.

## Worked example

```
Wrong:  "We need 40 interviews to be statistically valid."
Right:  Round 1 — 5 users, task: submit a repeat order.
        Fix the 6 problems found.
        Round 2 — 5 users, same task, plus 2 new.
        3 problems remain, 2 are new.

40 interviews would have found the same 6 problems in round one,
spread over ten weeks.
```

## Variations

- **B2B with few users** — the population is small, so the sample is a large share of it. Say so, and
  weight findings by how many accounts they represent.
- **Accessibility research** — participants with assistive technology are a distinct group and need
  their own round, not a token inclusion in a mainstream one.
- **Longitudinal** — retention questions need time, not more participants. A diary study with 10 people
  over a month beats 100 one-off interviews.
- **Analytics first** — numbers tell you where the drop-off is, not why. Use them to choose who to talk
  to, then ask.

## Where this bends

Assumes the population is broad. A specialised population of two hundred users is not sampled by five, and the
sample becomes a judgement about who to ask rather than a formula. `nng-5users`

## Signals you got it wrong

- Every participant agreed with the concept.
- You can quote an opinion but not an incident.
- The sample size was chosen before the method.
- Findings are a list of requests rather than a list of problems.
