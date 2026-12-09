---
id: incident-response
component: incident-response
domain: devops
summary: Stabilise first, diagnose second, and write the postmortem without blame.
load_when: Something is down, degraded, or losing money right now — "the site is down".
bends_when: the incident is a security event — stabilising destroys evidence and the order of operations changes
sources: [sre-book]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**The cost of declaring early and the cost of declaring late are asymmetric.** Ten minutes on a false alarm is cheap; ten minutes of undeclared customer impact is not. → Declare on suspicion and assign roles before diagnosing.

**The commander who debugs stops holding the whole picture.** Someone must connect the timeline, the mitigation and the communication while others go deep. → Separate the coordinating role from the operating one.

**Recovery and diagnosis compete for the same minutes.** The rollback is usually available before the root cause is known. → Stabilise first with the fastest mitigation and write the cause down afterwards.

**Memory tidies an incident into a story that teaches nothing.** Reconstructed timelines lose the confusing steps that explain why the fix was slow. → Write the timeline with timestamps as it happens and communicate on a fixed cadence even with no news.

**A postmortem without an owned change is a document.** Naming a person produces a lesson about caution rather than a guardrail. → Ask what made the mistake easy and give every action an owner and a date.

## What good looks like

One person is coordinating, the mitigation is chosen for speed rather than elegance, communication
happens on a cadence, and the postmortem changes a system rather than a person.

## How to

1. Declare early. A false alarm costs ten minutes; a late declaration costs customers. The cost is
   asymmetric, so declare on suspicion.
2. Assign roles, even on a team of three:

   | Role | Does |
   |---|---|
   | Incident commander | decides, does not debug |
   | Communications | updates stakeholders on a cadence |
   | Operations | runs the commands |

   The commander not debugging is the point: someone must hold the whole picture while others go deep.
3. Stabilise before diagnosing. Roll back, fail over, disable the flag, shed load. The cause can wait
   until the bleeding stops — and the rollback is usually the fastest mitigation available.
4. Write the timeline as it happens, with timestamps. Memory reconstructs incidents into a tidier story
   than they were, and the tidy version teaches nothing.
5. Communicate on a schedule even with nothing new: "still investigating, next update in 30 minutes". An
   update with no news is what stops a stakeholder from escalating to find out.
6. Separate the postmortem from the incident. Blameless means "what made this easy to do?", not "who did
   it" — and the answer is usually a missing guardrail.
7. Give every action item an owner and a date, and track them like any other work. A postmortem with
   unowned actions is a document, not a change.

## Worked example

```
14:02  alerts: p99 > 2s on checkout
14:04  declared sev-2, IC assigned
14:06  last deploy was 13:55 → rollback started
14:09  p99 back to 220ms
14:30  mitigation confirmed, monitoring
15:10  resolved
```

Four minutes from declaration to mitigation, because the rollback was the first hypothesis rather than
the last.

## Variations

- **Severity levels** defined in advance (customer impact, not internal importance), so the response is
  not negotiated during the incident.
- **Runbooks** per known failure mode: symptom, check, action. They shorten the first ten minutes, which
  are the most expensive ones.
- **Game days** to rehearse the runbook. A runbook nobody has executed is a hypothesis.
- **A small incident with no postmortem** when the cause is already known and the fix is already shipped.
  Ceremony for its own sake dilutes the ones that matter.

## Where this bends

Assumes the incident is an outage. A security event is different: stabilising destroys evidence and the order of operations changes. `sre-book`

## Signals you got it wrong

- The commander is also the person with a terminal open — nobody is holding the whole picture.
- Mitigation waited for a root cause — diagnosis and recovery were run as one step.
- Stakeholders learning about the outage from customers.
- A postmortem that names a person and closes with "be more careful" — no system changed.
- Action items from three incidents ago, still open, with no owner.
