---
id: maintenance
component: maintenance
domain: technical-documentation
summary: Docs go out of date in the same commit as the code, so make the change the trigger.
load_when: Docs are out of date, wrong, or nobody updates them after a change — "the docs are wrong".
bends_when: the behaviour changed in a dependency or behind a flag — no diff in the repository touches the page, so nothing triggers the update
sources: [diataxis, google-style]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**A change you cannot see is a change you cannot schedule.** Docs-as-code ties the update to a diff in this repository, but a dependency upgrade or a flag flip changes behaviour without touching a file here, so no review will surface the need. → Attach the review trigger to the release or the flag, not only to the file diff.

**An executable example fails in public; a fenced block fails silently.** A snippet that is compiled or run turns an API change into a build failure, which is the only reliable signal that the page is now wrong. → Keep examples in real files executed by CI against the version the docs claim to describe.

**Undated documentation is assumed current.** A page with no version or verification date gives the reader no way to tell whether it is stale, and the staleness is discovered only when someone tries it. → Put a version, a date and a visible last-verified marker on anything that can go stale.

**Repeated questions are documentation defects with a known fix.** A ticket answered from a page that did not answer it is a measurement of that page, not of the user's attention. → Tag tickets by the page they should have answered and fix the page.

## What good looks like

A behaviour change and its documentation change land together, and a stale page is detectable rather than
merely embarrassing.

## How to

1. Treat the doc change as part of the code change. The same pull request, the same reviewer — anything
   deferred to "docs later" is deferred indefinitely.
2. Make examples executable. A code sample in a test or a doctest fails the build when it stops working;
   one in a fenced block fails silently for years.
3. Put a date and a version on anything that can go stale, and a `last_verified` field the team can see.
   Undated documentation is assumed current, which is the failure mode.
4. Check the docs on a schedule, not on complaint: a quarterly pass that reads each page's first line and
   asks whether it is still true.
5. Delete pages for removed features in the same release. A page describing a feature that no longer exists
   costs a support ticket every time someone finds it.
6. Link from the code to the doc, and the doc to the code, so a reader can check which is current — and so a
   rename breaks a link instead of a fact.
7. Watch what people ask. Repeated questions are documentation defects with a known fix.

## Worked example

```
tests/docs/test_quickstart.py

def test_quickstart_example_runs():
    # the exact snippet from docs/quickstart.md, executed
    client = Client(token="test")
    assert client.orders.create(amount_cents=100).status == "open"
```

The day the API changes, this fails and the doc gets fixed by whoever broke it.

## Variations

- **Docs-as-code** in the same repository with the same review, which is the only version that stays true
  for a fast-moving library.
- **Separate docs site** for a product with its own release cadence: versioned, with the current version
  being the default and old versions frozen.
- **Support-driven fixes**: tag every ticket that was answered by documentation, and fix the page rather
  than only answering.

## Where this bends

Assumes a code change is the trigger. A dependency upgrade or a flag flip changes behaviour with no diff in the
repository; the trigger has to be the release or the flag, not the file. `google-style`

## Signals you got it wrong

- A README whose install command no longer works.
- Examples that reference functions that were renamed two releases ago.
- A "docs" ticket open for longer than the feature it describes took to build.
- Nobody can say when a page was last read by a human.
