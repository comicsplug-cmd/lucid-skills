---
id: prototyping
component: prototyping
domain: ux
summary: Choose the fidelity that answers the question, then throw the prototype away once it has.
load_when: Deciding how to test an idea — "we built a clickable prototype and learned nothing".
bends_when: the question is about feel — timing, weight, or gesture cannot be answered by a clickable mock, and the fidelity has to be the real thing
sources: [lukew, nng-5users]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Fidelity is chosen by the question, not by the deadline.** Paper answers information order and a clickable mock answers navigation and labels, and neither contains timing, weight or gesture. → Build to the coarsest fidelity that can fail on the assumption you are testing.

**A prototype that demonstrates every screen answers nothing precisely.** Showing the whole design spreads attention across choices and takes weeks, while the risk usually lives in one interaction. → Name the riskiest assumption and make the smallest thing that could disprove it.

**Lorem ipsum hides the content problems it was meant to replace.** Most usability problems are content problems, and placeholder text removes exactly the labels and empty states that would reveal them. → Use real content in the test.

**A prototype promoted to production carries its shortcuts forward.** Those shortcuts were acceptable because it was disposable; once shipped, nobody revisits them. → Discard it once the answer exists, or treat it as production code with a review.

## What good looks like

Fidelity is chosen to answer one question, the prototype is tested with real content, and it is discarded once the answer exists. Nobody mistakes the prototype for the product.

## How to

1. Match fidelity to the question: paper for flow and information order, clickable for navigation and labelling, coded for timing, motion and edge cases.
2. Test the risky assumption, not the whole design. A prototype that demonstrates every screen answers nothing precisely, and takes three weeks to build.
3. Use real content. Most usability problems are content problems, and lorem ipsum hides exactly those.
4. Keep it disposable unless you intend to ship it. A prototype promoted to production carries its shortcuts into the product, and nobody revisits them.
5. Five participants per round finds most problems; three rounds of five beat one round of fifteen, because each round tests a fixed design.
6. Ask for a task, not an opinion: "show me how you'd cancel your subscription" beats "do you like this layout".
7. Record what broke and change the design, not the prototype. Patching mid-session teaches you about the patch.

## Worked example

```
question   can people find the refund policy?
fidelity   clickable, 6 screens, real copy
method     5 users, task-based, think-aloud
outcome    4 of 5 looked under "Account", not "Help"
```

The answer arrived in a day and changed the navigation, not the visual design.

## Variations

- **Wizard-of-Oz** fakes the backend behind a human, which is the cheapest way to test an AI or service concept before building it.
- **Concierge** delivers the outcome manually to test demand; it tests the value proposition, not the interface.
- **Code prototypes** in the production stack answer feasibility questions and tempt teams into shipping them.
- **Design sprints** compress a week into a testable prototype; the compression is the method, not the point.

## Where this bends

Assumes the question is about structure. Timing, weight and gesture cannot be answered by a clickable mock, and
the fidelity has to be the real thing before the question is asked. `lukew`

## Signals you got it wrong

- A high-fidelity prototype used to answer a flow question.
- Lorem ipsum in a test about comprehension.
- One round of testing, after the design was finalised.
- A prototype that became production code with no review.
- Findings recorded as opinions because no task was set.
