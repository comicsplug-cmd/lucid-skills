---
id: acceptance
component: acceptance
domain: current-affairs
summary: The owner decides; the checker never grades its own finding.
load_when: A proposal is awaiting a decision, or a stale claim keeps returning — "who approves this change".
bends_when: the owner is also the author — self-acceptance is the default failure and a second reader is the control
sources: [icmje, retraction-watch]
verified: 2026-12-07
recheck_by: 2028-12-07
---

## Principles

**Ownership determines who may accept.** A central reviewer has no authority over a domain they do not maintain. → Name the owner from the guide, not from the proposal.

**A rejection without a reason returns next quarter.** The same finding is proposed again because the earlier argument was never recorded. → Record the reason that will still hold later.

**When the owner also wrote the document, self-acceptance is the default.** There is no second reader to catch the author's blind spot. → Bring in a second reader, or record the conflict explicitly.

## What good looks like

Every proposal has a named decision maker, a recorded verdict and reason, and a follow-up date where the
answer is deferred. The checker's confidence is evidence, not authority.

## How to

1. **Name the owner from the guide, not from the proposal.** The owner is whoever maintains that domain's
   guides. A central reviewer decides nothing about a domain they do not own.
2. **Accept on evidence, not on the checker's confidence.** "Changed" with a source quote is reviewable;
   "this looks out of date" is not.
3. **Reject with a reason that survives.** "We intentionally describe the draft, not the release" is a
   reason. "No" is not, and the same proposal returns next quarter.
4. **Defer with a date.** A claim awaiting an announcement gets a follow-up date. Indefinite deferral is
   how stale guidance becomes permanent.
5. **Re-run the check after acceptance.** Verify the replacement landed and the old claim is gone. A
   proposal marked accepted with no edit is a bookkeeping error.
6. **Keep the ledger small and current.** Open proposals are a queue; a queue of forty means the process
   is not working, whatever the acceptance rate says.

## Worked example

```
Proposal CA-2026-12-07-03
owner      devops
verdict    accepted 2026-12-08
reason     source quote matches; effective date already passed
applied    commit 7e23a91, recheck_by advanced to 2027-03-07
re-checked 2026-12-08 — old claim absent, new text present

Proposal CA-2026-12-07-04
owner      web
verdict    rejected
reason     the guide intentionally describes WCAG 2.2 as the
           recommendation; WCAG 3.0 is a working draft and is
           deliberately not cited as current
```

The rejection is as valuable as the acceptance: it stops the next sweep proposing the same error.

## Variations

- **Owner unavailable** — defer with a date and flag it. A checker appointing itself owner is how
  the roles merge.
- **Disputed evidence** — take the claim to the primary source again together. Two people reading the
  same passage usually settles it.
- **Urgent safety issues** — escalate rather than wait for the normal queue, but the owner still applies
  the change.
- **Quarterly review** — look at the ledger, not the guides. Accepted, rejected, and deferred counts tell
  you whether the sweep is finding real drift.

## Where this bends

Assumes a second reader exists. Where the owner is also the author, self-acceptance is the default and nothing catches it. `icmje`

## Signals you got it wrong

- The checker marked its own proposal accepted.
- A rejection has no reason.
- An accepted proposal was never applied.
- The same finding appears in three consecutive sweeps.
