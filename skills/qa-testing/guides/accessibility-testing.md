---
id: accessibility-testing
component: accessibility-testing
domain: qa-testing
summary: Automate the detectable third, then walk every flow with a keyboard and a screen reader.
load_when: Adding accessibility checks to a test suite — "the axe scan is green so we're accessible".
bends_when: nobody on the team uses a screen reader daily — the automated third passes and the walk is a sighted tester's guess reported as a finding
sources: [webaim, wcag22, google-testing]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**An automated scan sees the mechanically checkable third.** Missing names and contrast are decidable; focus order after a modal and a screen-reader announcement are not. → Automate the cheap third and walk the flows by hand.

**A tool's severity is not a user's impact.** A violation labelled moderate can block a checkout while a high one merely annoys a page. → Triage by the task it prevents, not by the scanner's category.

**A sighted tester's screen-reader walk is a guess with no oracle.** Without daily practice the tester cannot tell an incorrect announcement from a correct one. → Have someone who uses assistive technology walk the flow.

## What good looks like

Automated scans run on every build and catch the mechanical failures — missing names, contrast, duplicate ids. A person then completes each core flow with a keyboard only and with a screen reader, and the findings are filed as bugs like any other.

## How to

1. Run an automated scan (axe, Pa11y) in CI and fail on new violations. It reliably catches about a third of issues, and those are the cheap third.
2. Add a keyboard-only pass per core flow: Tab to every control, operate it with Enter or Space, confirm focus is visible and never trapped. This is manual and cannot be automated.
3. Add a screen-reader pass: one flow, one screen reader (NVDA or VoiceOver), one tester. Listen for a control announced without a name, or a state change announced never.
4. Test at 200% zoom and at 320px width; reflow and clipping failures appear there and nowhere else.
5. Check the things scanners cannot: heading outline, error announcement, focus order after a modal opens, and whether an icon means anything.
6. Put the manual passes in the release checklist with a named person, not in a document nobody opens.
7. Treat a violation as a defect with a severity — an unusable checkout is not a nit because a tool called it "moderate".

## Worked example

```yaml
- run: npx axe --exit-code-threshold 0 $URL     # blocking, mechanical
# manual, per release, recorded:
#   keyboard pass: checkout, settings
#   screen reader: checkout (NVDA)
```

## Variations

- **Component-level tests** (jest-axe) catch regressions in a design system once, instead of on every page.
- **Native apps** need the platform's own tooling — Accessibility Scanner on Android, VoiceOver on iOS — not a web scanner.
- **Legal conformance** (WCAG 2.2 AA) needs an audit by someone qualified; a green pipeline is not a conformance statement.
- **Usability testing with assistive-technology users** finds the problems that pass every rule and still block the task.

## Where this bends

Assumes someone can walk the flow with assistive technology. Automation covers the detectable part; the rest
needs a person who uses the tool, and a sighted tester's guess is a claim with no evidence. `webaim`

## Signals you got it wrong

- A green scan reported as compliance.
- Nobody on the team has used the product with a keyboard for a full flow.
- Violations triaged by the tool's severity rather than by task impact.
- Accessibility tested once, before launch, and never again.
- An issue closed because "the scan no longer flags it".
