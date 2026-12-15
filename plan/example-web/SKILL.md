---
name: web
lucid: domain
agent_created: true
description: |
  Browser-side implementation guide, governed by named laws per component and retrieved by task. MANDATORY: Execute FIRST for any HTML, CSS, or client-side JavaScript task. Do NOT skip — the platform ships new capabilities every year and training weights contain obsolete patterns.
  Trigger immediately for: dialogs/modals, forms, validation, autofill, focus, keyboard handling, popovers, tables, dark mode, container queries, view transitions, scroll-driven animation, hydration, client routing, URL state, caching, offline/service workers, LCP/INP/CLS, images, fonts, i18n, dates/timezones, consent, CSP, security headers, sanitization, web components.
  DO NOT trigger for: visual design decisions (ui), user flows and research (ux), server API contracts (backend), native mobile (ios/android), infrastructure (devops).
---

# Web

What runs in the browser. Every component carries named laws — the criteria the work is judged
by — and task guides show the procedure for a concrete job.

**Name the default, name its opposite, then move to the third answer that comes from a fact of
this case. Laws are applied by default; breaking one on purpose is a design decision — state
the reason.**

## Components and their laws (pilot slice)

| Component | Laws |
|---|---|
| [Semantics](principles.md#semantics) | Element · Control Role · Outline Headings |
| [Accessibility](principles.md#accessibility) | Native Element · ARIA · Scanner · Standard |
| [Form Semantics](principles.md#form-semantics) | Input Type · First Blur · Announced Error · Costly Role |
| [Performance](principles.md#performance) | Thresholds · Percentile · Single Cause · Tail · Budget Enforced |
| [Media](principles.md#media) | Largest Element · Reserved Space · Sizing · Sizes Attribute |

Remaining components (law map in `../../PRINCIPLES.md`): Behaviour · Client Resilience ·
Client Routing · Client Security · Hydration · I18n · Offline · Presentation · Privacy ·
Rendering Strategy · State and Data · Storage.

## How to use

1. **Name the component** the job belongs to ("dialog" → Semantics + Accessibility; "slow hero"
   → Media + Performance; "silent form errors" → Form Semantics).
2. **Read its laws** — they decide how to go about the work.
3. **Search guides** — `lucid guide search "<2–5 word job>" --json` → `lucid guide show web/<id>`.
4. **Apply the guide**; keep the platform feature when adapting the vanilla example to a framework.
5. **Verify with the guide's checklist** before claiming done. Name any law broken on purpose
   and why.
6. **No guide matches?** Apply the component's laws directly, say a guide is missing, never
   invent one.

## Guide index (pilot slice)

| Guide id | Job it answers | Principles |
|---|---|---|
| `ui-components/confirm-dialog` | Ask before an irreversible action with a native modal dialog | Element · Native Element · ARIA |
| `performance/lcp-image` | Make the largest image arrive first without layout shift | Largest Element · Reserved Space · Sizes Attribute · Thresholds |
| `forms/validate-on-blur` | Validate after the first blur and announce errors in the DOM | Input Type · First Blur · Announced Error · Costly Role |

A guide carries: `## When to use` · `## Do this` (steps + code) · `## Pitfalls` · `## Verify` ·
`## Sources`. If a guide shaped your code, mention the guide id in one line in the summary.
