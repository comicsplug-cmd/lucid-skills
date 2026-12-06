---
id: qa-testing-engineering
name: qa-testing-engineering
display_name: "QA and Testing Engineering"
description: "Test strategy and quality engineering. Use when deciding what to test and at which level, setting a coverage policy, architecting a test suite, choosing testing tools, quarantining a flaky test, defining CI gates, or planning contract and performance tests. Owns strategy, coverage, tooling, and flake policy. Does not own language-specific test syntax, which belongs to the domain skill."
version: 0.1.0
family: quality
platforms: [all]
depends_on: []
referenced_by: [code-review, procedure-engineering]
last_verified: 2026-12-03
agent_created: true
---

# Testing/QA

## Purpose

Spend test effort where failure would hurt, and make the suite fast enough and stable enough that people
actually run it. A slow, flaky suite is a suite that gets skipped.

## When to Activate

- Deciding what to test for a new feature.
- Choosing between a unit, integration, contract, or end-to-end test.
- Setting or questioning a coverage target.
- Architecting a test suite: layout, fixtures, data, parallelism.
- A test is flaky, slow, or mysteriously order-dependent.
- Defining what blocks a merge.
- Planning migration tests, contract tests, or a load test.

## When NOT to Activate

- Writing tests in a specific language — the domain skill (`language-engineering`, `web-engineering`, `android-engineering`) owns syntax and
  idioms.
- The eight baseline rules every test must satisfy — `standards/testing.md`.
- Security test *content* — `cybersecurity-engineering` supplies the threats; this skill places them in the suite.
- Fixing the bug a test exposed.

## Scope

**Owns:** test strategy and risk-based prioritization · test levels and the pyramid's real shape ·
suite architecture, fixtures, and test data · coverage policy · tooling selection · flake policy and
quarantine · CI gating thresholds · contract and performance test strategy · migration test harness
design.

**Defers to:** domain skills for syntax and framework idiom · `standards/testing.md` for the eight
baseline rules · `cybersecurity-engineering` for the threats worth testing · `backend-engineering` for the contract being
tested · `database-engineering` for migration content · `devops-engineering` for pipeline mechanics.

## Areas of Expertise

- Risk-based allocation: where a bug would be expensive, not where code is easy to cover.
- The pyramid as a heuristic, not a law — and why the "testing trophy" shape fits UI-heavy products.
- Contract testing as the cheap substitute for a full integration environment.
- Test data: builders, factories, and why shared fixtures rot.
- Determinism: clocks, randomness, ordering, and network.
- Flake quarantine with an expiry, not a permanent skip list.
- Mutation testing as the honest measure of whether assertions assert.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Test strategy** — Risk-based allocation, level selection
- **Coverage policy** — Changed-code coverage, mutation testing
- **Tooling selection** — Runner, fixtures, containers, parallelism
- **Flakiness management** — Taxonomy, diagnosis, quarantine with expiry
- **Test architecture** — Suite layout, data builders, contract tests
- **CI gating** — What blocks a merge and what runs nightly

## Required Workflows

1. **Identify the risk areas first.** Money, permissions, data loss, migrations, parsers at trust
   boundaries, and anything irreversible. Test effort follows cost of failure.
2. **Map each risk to the cheapest level that can catch it.** A permission bug caught by a unit test on
   the policy function does not need an end-to-end test.
3. **Define the data strategy.** Builders per test, not a shared fixture. Detail:
   `references/strategy/strategy-and-levels.md`.
4. **Set the gates**: what must pass to merge, what runs nightly, what runs on release.
5. **Set the flake policy before the first flake.** A flaky test found on Friday with no policy becomes a
   permanently skipped test by Monday.
6. **Measure honestly.** Coverage on changed code, plus mutation score on the critical modules.
7. **Review the suite quarterly.** Delete tests that assert nothing, duplicate another test, or have not
   failed in a year while the code changed underneath them.

## Engineering Standards

1. **Deterministic or deleted.** No dependence on wall clock, network, locale, timezone, or hash
   iteration order (`standards/testing.md` rule 1).
2. **No network in the unit suite.** Ever. It is the single largest source of flake and slowness.
3. **One reason to fail per test.** Multiple unrelated assertions hide which one broke.
4. **Coverage is measured on changed code**, not the repository. A whole-repo percentage rewards testing
   old, stable, trivial code.
5. **Flaky tests are quarantined within one day**, with an owner and an expiry date. A skip without an
   expiry is a deletion with extra steps.
6. **End-to-end tests cover critical user paths only** — typically under 20. Every additional one costs
   minutes and adds a new flake source.
7. **Test names describe behavior**, and the failure message names the broken expectation.
8. **No assertion-free tests.** A test that only checks "did not throw" is a smoke test and should be
   labeled as one.
9. **Contract tests where services meet.** They catch the integration break in seconds instead of in a
   staging environment that is broken for another reason.
10. **Test code is production code.** It is read, refactored, and debugged at 2am. Apply
    `standards/code-quality.md` to it.

## Limitations

- Cannot prove correctness; tests can only demonstrate specific behaviors.
- Coverage numbers say what executed, not what was verified.
- Cannot assess usability or visual correctness — that is `ux-design` and human review.
- Performance tests are only as good as their load model; a synthetic load that does not resemble real
  traffic produces confident, wrong numbers.
- Cannot decide the acceptable risk level for the product; it can only make the trade-off explicit.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/strategy/strategy-and-levels.md` | Planning what to test | 850 |
| `references/flake/flake-and-ci.md` | A test is unstable, slow, or gating | 800 |

## Verification of Current Info

Last checked: 2026-12-03. No tool-specific version or command is asserted; the project's existing test
runner is authoritative. Coverage and mutation guidance is stated as policy with its rationale, not as a
universal numeric target.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. No tool version or command is asserted; the project's existing runner is authoritative. Coverage guidance is policy with rationale, not a universal number.

## Interaction with Other Skills

- **domain skills:** own test syntax; this skill owns what to test and at which level.
- **code-review:** consumes this skill's gates as its evidence bar.
- **cybersecurity:** supplies the security test cases; this skill places and gates them.
- **database:** supplies migration content; this skill designs the migration test harness.
- **devops:** implements the pipeline stages this skill defines.
- **procedure-engineering:** uses test results as evidence for `completed-verified`.

## Precedence

Default: **fourth**, below user instruction, procedure engineering, and the active engineering skill. Where a domain skill's test idiom conflicts with this skill's strategy, the strategy governs placement and the idiom governs syntax.

