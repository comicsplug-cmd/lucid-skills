---
id: discovery
component: discovery
domain: product-management
summary: Talk to people about the last time it happened, and keep several solutions alive.
load_when: Deciding what to build, or validating that a problem is real — "should I build this".
bends_when: the event is rare or has never happened — recall is reconstruction, and the useful evidence is the artefact, not the account
sources: [ost, jtbd]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**A specific past event is evidence; a future preference is politeness.** People describe what they would do accurately enough to agree with any feature you describe, but reconstruct a past incident with a time, a place and a workaround you can inspect. → Ask when it last happened and record the incident, not the opinion.

**An artefact outlives the interview that produced it.** For a rare or never-yet event, memory is rebuilt at the moment of asking and reshaped by the question; the spreadsheet, ticket or copy-paste is the record that survives. → When the event is rare, collect the artefact and treat the retelling as a hypothesis.

**One opportunity with one solution is a decision wearing research's clothes.** Converging early hides the other problems the same request could be about, and the first idea then has to defend the whole tree. → Keep two or three deliberately different solutions under each opportunity until a test removes one.

**A tree is a map of what could be tried, not a backlog.** Forty branches cannot be discussed, so a large tree stops being read and becomes a list legitimising whichever branch someone already liked. → Hold three opportunities at a time and test the riskiest assumption under each.

## What good looks like

An opportunity map with a desired outcome at the root, real customer problems as branches, and more
than one candidate solution under each. Interviews describe specific past behaviour rather than
opinions about the future.

## How to

1. **Start from an outcome, not a feature.** One measurable change in customer or business behaviour —
   trial-to-paid from 15% to 25% — is the root of the tree.
2. **Build the opportunity layer from interviews.** Opportunities are customer needs, pains, and
   desires in their words. Three at a time, not thirty; a tree with forty branches is a list.
3. **Keep solutions plural.** Two or three per opportunity, deliberately different in kind. The point
   of the tree is to prevent converging on the first idea anyone liked.
4. **Test assumptions, not the solution.** For each candidate, name the riskiest assumption — that
   people have the problem, that they would notice the change, that it is usable — and run the cheapest
   test that could fail.
5. **Ask about the last time.** "When did this last happen? Walk me through it." Specific past
   behaviour is evidence; "would you use a feature that..." is politeness.
6. **Interview continuously.** Weekly, small, alongside delivery. Discovery that happens in a phase
   produces a decision made once and then defended.

## Worked example

```
Outcome: trial -> paid 15% -> 25%

Opportunity 1: "I can't tell if it will work with my data"
  - a sample with their own file
  - a sandbox with fake data
  - a recorded walkthrough of their scenario

Opportunity 2: "I don't know who approves this"
  - pricing page names the approver role
  - a shareable one-page summary

Opportunity 3: "I'll evaluate next quarter"
  - a scheduled reminder they set themselves
```

Note that no branch says "improve onboarding". That is a solution-shaped opportunity, and it hides
which of the three problems it addresses.

## Variations

- **B2B** — interview the user and the buyer separately; they have different outcomes and often
  conflicting ones.
- **Existing products** — the opportunity layer is already partly visible in support tickets and
  abandonment points. Use them to choose who to interview, not as a substitute for asking.
- **Internal tools** — the "customer" is a colleague and observation beats interviewing: watch the
  spreadsheet get filled in.
- **Regulated domains** — some opportunities cannot be acted on. Keep them on the tree with a note, so
  the constraint is visible rather than silently shaping the design.

## Where this bends

Assumes the customer remembers the occasion. For a once-a-year or never-yet problem, recall is reconstruction;
the useful evidence is the artefact — the spreadsheet, the workaround, the ticket. `jtbd`

## Signals you got it wrong

- Every interview confirmed the idea.
- The tree has one solution per opportunity.
- You can quote a preference but not an incident.
- Discovery stopped when delivery started.
