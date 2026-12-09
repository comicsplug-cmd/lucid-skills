---
id: e2e
component: e2e
domain: qa-testing
summary: Keep a handful of journeys chosen by business risk, and select elements the way a user finds them.
load_when: Adding end-to-end browser tests — "the e2e suite takes 40 minutes and fails on things nobody changed".
bends_when: the copy and layout change by experiment — role and label selectors are moving targets, and the suite's cost is maintenance, not runtime
sources: [fowler-testpyramid, google-testing]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**An end-to-end test buys assembly evidence, not logic coverage.** It is the only test that sees the parts wired together, and that is worth its slowness once rather than twenty times. → Keep a handful of journeys chosen by business risk.

**A selector is a declaration of what counts as the same interface.** A role or accessible name survives a refactor; a CSS path does not. → Select the way a user finds the control.

**When copy and layout change by experiment, every semantic selector moves.** The suite's cost shifts from runtime to maintenance, and no naming scheme is an anchor. → Use a stable contract for the assertion or let that check go.

## What good looks like

A short list of journeys — the ones that cost money or trust if they break — runs against a browser matrix justified by analytics. A failure points at a user-visible break, not at a selector.

## How to

1. Choose journeys by business risk: sign-up, login, checkout, the one flow that produces revenue, the one that loses data. Five to fifteen tests in total.
2. Keep the pyramid. End-to-end verifies that the parts are wired together; logic belongs in unit tests. A suite of four hundred browser tests is a slow unit-test suite with worse error messages.
3. Select by role and accessible name — `getByRole('button', { name: 'Pay' })` — which survives refactors and doubles as an accessibility check. Test ids are the fallback; CSS classes are not a contract.
4. Own the data. Seed through the API, reset per test, and never depend on a row another test created. A suite that assumes yesterday's data fails on Monday.
5. Parallelise with isolated tenants or a schema per worker. Shared state is the largest single source of flakiness.
6. Treat a flaky test as a defect: quarantine it with an owner and a date, or delete it. An automatic retry hides a real regression one time in ten.
7. Keep the browser matrix honest — the browsers in your analytics, not every combination the vendor offers.

## Worked example

```js
await page.getByLabel('Email').fill(user.email);
await page.getByRole('button', { name: 'Sign in' }).click();
await expect(page.getByRole('heading', { name: 'Invoices' })).toBeVisible();
```

Three lines, no selectors tied to markup, and a failure that names a screen.

## Variations

- **Visual regression** catches layout breaks that assertions miss; it needs a stable rendering environment or it produces noise.
- **Component-level browser tests** (Playwright component testing) sit between unit and e2e and cover most interaction bugs far faster.
- **Mobile web** needs a real device for touch and viewport behaviour; an emulated viewport tests the CSS, not the browser.
- **Authenticated journeys** should reuse a stored session rather than driving the login form in every test.

## Where this bends

Assumes the interface is stable enough to name. Where copy and layout change by experiment, every semantic
selector is a moving target and the real cost is maintenance, not the run. `google-testing`

## Signals you got it wrong

- Selectors like `.btn-primary > div:nth-child(2)`.
- Tests that fail only when run in parallel.
- A suite that re-tests the login form in every spec.
- `waitForTimeout(3000)` between an action and an assertion.
- Retries configured to three, so a genuine regression passes on the third attempt.
