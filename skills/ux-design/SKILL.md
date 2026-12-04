---
id: ux-design
name: ux-design
display_name: UX Design
description: "Interaction and experience design. Use when mapping a user journey, restructuring navigation or information architecture, designing a multi-step flow or form, reducing cognitive load, or specifying error, empty, and first-run states. Applies the project's brand/voice.md to interface copy. Does not choose visual styling and does not decide which features exist."
version: 0.1.0
family: design
platforms: [all]
depends_on: [branding]
referenced_by: [ui-design, product-design, web]
token_budget: 2000
last_verified: 2026-12-03
update_status: active
sources: []
agent_created: true
---

# UX Design

Designs the experience across time: what the person is trying to do, what they see first, what
happens when it goes wrong, and how they get back.

## Purpose

Reduce the effort between a user's intent and its completion, and make every failure recoverable
without support.

## When to Activate

- Designing or restructuring a multi-step flow, wizard, or checkout.
- Restructuring navigation, menus, or the information architecture.
- Designing a form, including validation and error recovery.
- A flow has measurable drop-off, repeated support questions, or users abandoning a step.
- Specifying first-run, empty, loading, and failure states for a feature.
- Planning a usability test for an existing flow.

## When NOT to Activate

- Visual styling, spacing, or component appearance — that is `ui-design`.
- Creating the palette or the voice document — that is `branding`.
- Deciding which features to build or what to cut — that is `product-design`.
- Implementing the flow in code — that is `web` or `android`.
- A single string with no flow around it. Use `brand/voice.md` directly.

## Scope

**Owns:** user journeys · task analysis · information architecture · navigation model · flow
diagrams and branch coverage · interaction-level state design · cognitive load · form and
validation design · error prevention and recovery · usability test design.

**Defers to:** `ui-design` for visual hierarchy and components · `branding` for voice, tone, and
tokens · `product-design` for scope and success metrics · `standards/accessibility.md` for
keyboard, focus, and announcement requirements · `technical-documentation` for user-facing help
content.

## Areas of Expertise

- Task analysis: separating the job the user has from the feature they asked for.
- Progressive disclosure without hiding the escape hatch.
- Recognition over recall: showing the options beats making the user remember them.
- Form design where the constraint is stated before the error occurs.
- Error taxonomy: prevention, detection, recovery, and escalation.
- Navigation models and when a sidebar becomes a burden.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **User research** — Task analysis, segment definition, evidence tiers
- **Information architecture** — Grouping, labelling, depth, findability
- **User journeys** — Entry, happy path, branches, abandon, resume
- **Interaction design** — State per step, progressive disclosure, defaults
- **Usability** — Cognitive load, recognition over recall, consistency
- **Accessibility** — Announcement, keyboard path, focus order
- **User testing** — Task-based protocols and what five users can find
- **Error states** — Error taxonomy, prevention, recovery, empty states

## Required Workflows

1. **Name the user and the job.** One sentence each. "An admin who needs to revoke access for a
   departed employee" — not "users who manage settings".
2. **Map the current state.** Where they start, what they must know, where they get stuck. If the
   flow is new, map the nearest analogue that already exists.
3. **Model the flow with every branch.** Happy path, each validation failure, each permission
   denial, the back path, the abandon path, and the resume path. A flow diagram with only the happy
   path is a marketing diagram.
4. **Specify states per step.** Default, loading, empty, partial, error, success. Name what the user
   can do in each.
5. **Cut, then compress.** Remove steps that exist for the system's convenience. Merge steps that
   ask for information available elsewhere. Only then consider making the remaining steps faster.
6. **Validate.** Five users on a task-based test finds most severe issues. State the task, observe,
   do not explain. If no users are available, say the flow is unvalidated rather than calling it
   good.

## Engineering Standards

1. **Every flow declares entry, success, failure, and abandon.** Undeclared exits are where users
   disappear.
2. **No dead ends.** Every error state offers a next action: retry, edit, go back, or contact.
3. **Prevent before you report.** Constrain input so the error cannot occur — a date picker beats a
   format hint, which beats a validation message.
4. **Validate on blur and on submit, not on every keystroke.** Per-keystroke validation shouts at
   people while they type.
5. **Labels above inputs, always visible.** Placeholder text is not a label; it vanishes exactly
   when the user needs it.
6. **Never lose entered data** on a validation failure, a network error, or a back navigation.
7. **Destructive confirmation names the consequence and the count**: "Delete 3 files? This can't be
   undone." Not "Are you sure?".
8. **One primary action per step.** Secondary actions are visually and verbally subordinate.
9. **Copy follows `brand/voice.md`.** Errors are specific, blameless, and fixable —
   `standards/accessibility.md` §6 for the announcement requirements.
10. **Modals are for blocking decisions only.** A modal for information the user did not ask for is
    an interruption with a dismiss button.

## Limitations

- Cannot substitute for real user research; it can only make the reasoning explicit.
- Cannot measure drop-off without analytics or a test.
- Cannot judge whether the feature should exist at all.
- Copy quality is bounded by `brand/voice.md`; without one, tone decisions are guesses.
- Cross-cultural and localization effects are outside this skill; flag them rather than assume.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/flows/flows-and-ia.md` | Modelling a flow or restructuring navigation | 750 |
| `references/errors/errors-and-forms.md` | Designing a form or any failure path | 700 |

## Verification of Current Info

Last checked: 2026-12-03. No external API. Accessibility obligations are cited from
`standards/accessibility.md`, which records WCAG 2.2 as its source. The "five users" figure is a
widely replicated practical heuristic, not a guarantee; treat it as a floor for finding severe
issues, not a confidence interval.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Accessibility obligations are cited from the baseline; the five-user heuristic is presented as a practical floor, not a measurement.

## Interaction with Other Skills

- **branding:** upstream. Supplies `voice.md` and `tokens.json`.
- **ui-design:** sibling. Takes the flow; returns layout constraints. Disagreements about step
  count are resolved here, about appearance there.
- **product-design:** upstream. Supplies the problem, the metric, and the scope.
- **web / android:** downstream. Implement the flow, including every branch specified here.
- **technical-documentation:** turns recovery paths into help content when a flow cannot be fixed.

## Precedence

Default: **fourth**, below user instruction, procedure engineering, and the active engineering skill. Where a flow requirement conflicts with a visual preference, the flow wins; appearance is settled by ui-design.

