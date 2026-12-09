---
id: docs-testing
component: docs-testing
domain: technical-documentation
summary: Run every example in CI, and fail the build on a broken sample rather than on a reader's afternoon.
load_when: Setting up docs CI or a sample keeps breaking — "the tutorial hasn't worked since the last release".
bends_when: the example is a UI flow or a vendor console — there is nothing to execute, and the check is a scripted browser or a screenshot diff
sources: [diataxis, vale, google-style]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A sample inside the markdown is untested by construction.** Nothing compiles or runs it, so it can drift for years while every build stays green; extracting it makes the compiler read the same bytes the reader copies. → Keep every sample in a real file imported into the page.

**Testing against the branch documents a release nobody installed.** A sample passing on main says nothing about the version the page claims to describe, and the reader with a legacy install finds out first. → Run the sample matrix per supported version.

**External link checks should warn rather than block.** Third-party outages and rate limits have nothing to do with your change, and a red build for someone else's downtime trains people to ignore red. → Fail on samples and internal links, warn on external links and style.

**A screenshot is the executable equivalent for a UI flow.** A walkthrough through a vendor console has no command to run, so the only drift detector is a scripted browser or an image diff at the step where the interface changed. → Give non-code examples a mechanical check or accept that the page rots unmeasured.

## What good looks like

Every code sample is executed by CI against the version the docs claim to describe. Internal links resolve on every build. A broken example fails the pipeline instead of reaching a reader who then files a support ticket.

## How to

1. Extract samples into real files and import them into the page, so the compiler runs the same bytes the reader copies. An inline snippet is untested by construction.
2. Test against the version the docs describe. A sample run against `main` documents a release nobody has installed.
3. Check internal links on every build, and external links on a schedule with a cache — external checks are slow and fail for reasons that are not your defect.
4. Lint the prose for the rules you actually enforce: terminology, heading case, voice. A linter makes consistency cheap; reviewers spend their attention on accuracy instead.
5. Run the quickstart on a clean machine monthly. It is the one page where a single broken step loses the reader completely.
6. Fail the build on samples and internal links; warn on external links and on style. A red build for a third-party outage trains people to ignore red builds.
7. Version the docs with the code, and test the oldest supported version too — that is where the reader with a legacy install is stuck.

## Worked example

```yaml
- run: pytest --doctest-glob='*.md' docs/
- run: lychee --offline docs/**/*.md          # internal links, blocking
- run: vale docs/                            # prose rules, non-blocking
```

Three checks, three severities, one pipeline.

## Variations

- **Notebook-based docs** need execution on every build; a notebook saved with stale outputs is a screenshot pretending to be code.
- **Multi-version docs** run the sample matrix per supported version, which multiplies CI time and is the only honest way to support three releases.
- **API reference** is generated from the source, so it cannot drift; hand-written reference always does.
- **Screenshot tests** catch UI drift in docs, at the cost of noise whenever a theme changes.

## Where this bends

Assumes an example is executable. A UI walkthrough or a vendor console has no command to run; the equivalent is
a scripted browser or a screenshot diff, and without one the page rots unmeasured. `vale`

## Signals you got it wrong

- Code samples that exist only inside the markdown.
- A docs build that passes while the quickstart is broken.
- External link checks blocking every build, so the team disables the check.
- Docs tested against `main` and published for the last release.
- Style debated in review because no rule was ever written down.
