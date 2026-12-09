---
id: problem-framing
component: problem-framing
domain: product-management
summary: Write the problem in the customer's words before anyone names a solution.
load_when: A request arrives as a feature, or a discussion starts from a solution — "the user asked for a button".
bends_when: the problem is latent — the customer describes the workaround, so a frame in their words preserves the shape of the old solution
sources: [jtbd, ost]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**A request arrives as a solution because the requester has already designed one.** The feature they name is the answer they found, not the circumstance that made them look; deleting it leaves the real problem standing or shows there was none. → Strip every shippable noun from the sentence and check that it still describes a situation.

**The workaround is the competitor and its cost is the size of the opportunity.** People keep a spreadsheet or a copy-paste because it solves something the product does not; its repetition measures demand better than their stated enthusiasm. → Name what people do today and count what it costs before estimating the market.

**A circumstance segments; a demographic describes.** Two people with the same title want different things in different situations, and two with different titles want the same thing in the same situation. → Write the problem as a person in a situation making progress, not as a persona attribute.

**Latent needs hide inside the workaround's vocabulary.** Where the customer cannot name the problem, the words they do have describe the old solution, so a frame in their words smuggles that solution back in. → Translate the workaround into the progress it was making, then reframe without borrowing its nouns.

## What good looks like

The problem is stated as a circumstance a specific person is in, with evidence that they are in it,
and it survives having the proposed solution removed. If deleting the feature request leaves nothing to
say, there was no problem statement — only a preference.

## How to

1. **Separate the three layers.** What someone asked for (a feature), what they were trying to do
   (a job), and why it mattered then (the circumstance). Requests arrive at layer one; decisions need
   layer three.
2. **Use the customer's words.** "I have to re-enter the same order every Monday" is a problem. "We
   need bulk import" is a solution wearing a problem's clothes.
3. **Name the workaround.** Whatever people do today — a spreadsheet, a copy-paste, a colleague — is
   the real competitor; its cost is the size of the opportunity.
4. **State the circumstance, not the demographic.** The segment is the situation, not the attribute:
   two people in the same circumstance want the same progress, and two with the same title often do not.
5. **Write the evidence.** How many, how often, at what cost. A problem with no count is a hypothesis —
   label it.
6. **Check it is not a solution in disguise.** Rewrite without any noun that could be shipped; if the
   sentence still stands, it is a problem.

## Worked example

```
Request:    "Add a bulk upload button to the orders page."

Layer 1:    a button.
Layer 2:    enter 40 recurring orders each Monday without retyping.
Layer 3:    the Monday window is 90 minutes and finance closes at
            noon; a missed Monday delays invoicing by a week.

Evidence:   6 of 22 accounts do this weekly; support has 31 tickets
            about it in 6 months.

Workaround: a spreadsheet plus a copy-paste into the form, ~40 min.
```

The framed problem admits several answers — bulk upload, a saved template, a recurring schedule, an
API. The request admitted one.

## Variations

- **Internal tools** — the "customer" is a colleague; the circumstance is a step in their workflow, and
  the workaround is usually an undocumented private script.
- **B2B requests** — a named account asking for a feature may be describing their org chart, not the
  market. Ask how many other accounts share the circumstance before generalising.
- **Compliance-driven work** — the problem is a rule, not a person. State the rule and its deadline;
  the framing is about scope, not empathy.
- **Performance complaints** — "it's slow" is layer one. Which task, at what size, and what they do
  while waiting is layer three.

## Where this bends

Assumes the customer can name the problem. Where it is latent they describe the workaround, and a frame in their words preserves the old solution. `jtbd`

## Signals you got it wrong

- The problem statement contains a UI element.
- Nobody can say how many people have the problem.
- The workaround is "they ask us", which means you are the workaround.
- The team can build it but cannot say what would change.
