---
id: inclusive-design
component: inclusive-design
domain: ux
summary: Design for the edges — permanent, temporary and situational limits — and the middle gets easier.
load_when: Designing for users who are not like the team — "we tested with five people from the office and it works".
bends_when: the edge case is the majority — a form used mostly one-handed on a phone is not an edge, and the design has to start there
sources: [ms-inclusive, nng-heuristics]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Situational exclusion is the largest category because it is temporary for everyone.** A missing arm is permanent, a broken wrist temporary and holding a baby situational; the third case is most people at some point. → Frame the constraint as permanent, temporary or situational and name who it excludes.

**The edge becomes the centre when usage is concentrated.** A form used mostly one-handed on a phone is not a special case being accommodated but the primary case, so designing for it changes the layout rather than adding a mode. → Identify where the majority actually operates before deciding which case is the edge.

**A constraint that works at the edge works for the middle.** A control usable with one thumb, in sunlight and at 200% text size removes the same obstacles for a user with no constraint. → Design for the tightest constraint instead of adding an accessibility mode.

**Simulation cannot replace a user with the constraint.** A screen reader user hears what no empathy exercise reveals, and the team's assumptions survive until someone who depends on the path tries it. → Test with people who have the constraint.

## What good looks like

The design works for someone with one hand, on a train, in a second language, at 200% zoom, with a slow connection. The team has named who it excluded, and decided that deliberately rather than by omission.

## How to

1. Frame exclusion as permanent, temporary and situational: a missing arm, a broken wrist, holding a baby. The third case is everyone, which is why it is the easiest argument for the same fix.
2. Design for the constraint, not the average. A control that works with one thumb, in sunlight, at 200% text size works for the median user too.
3. Reduce cognitive load: one decision per screen, plain words, no time pressure on anything that is not genuinely urgent. Memory and attention vary by the hour, not just by person.
4. Give every input a non-visual path — a label, a keyboard route, an error that is announced — and every media element a text alternative.
5. Support text scaling and reflow: layouts that break at 200% are broken for a large fraction of users on a normal day.
6. Write for the reading level of the audience, not the team. Plain language is an accessibility feature, not a marketing tone.
7. Test with people who have the constraint. Five users with a screen reader find more than fifty assumptions from the team.

## Worked example

```
constraint      one-handed use on a moving train
design response primary actions within thumb reach, no gesture-only actions
who else wins   anyone carrying something, anyone with a temporary injury
```

## Variations

- **Permanent disability** needs assistive-technology testing, not simulation; a screen reader user hears what no empathy exercise reveals.
- **Low bandwidth** is a situational constraint that changes the whole information architecture, not just the image sizes.
- **Language and literacy** overlap with `language` and `ux/content-design`; the boundary is where the words are chosen.
- **Age-related change** — vision, hearing, motor precision, memory — is the largest and least served segment.

## Where this bends

Assumes the edge is rare. A form used mostly one-handed on a phone is the majority case, and designing for the
edge first changes the layout rather than adding a mode. `ms-inclusive`

## Signals you got it wrong

- "Accessibility" handled as a compliance ticket after the design is signed off.
- Gesture-only actions with no visible alternative.
- A form that requires precision tapping on a phone.
- Error messages that depend on colour to be understood.
- Usability testing done only with colleagues, on a laptop, on fast wifi.
