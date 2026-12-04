---
id: code-review
name: code-review
display_name: Code Review
description: "Review technique. Use when reviewing a diff or pull request, critiquing a proposed implementation, deciding whether a change is safe to approve, or structuring review comments so they land. Provides the reading order, a severity taxonomy, comment phrasing that gets acted on, and an evidence gate before approval. Does not implement the fix and does not own the security checklist content."
version: 0.1.0
family: quality
platforms: [all]
depends_on: []
referenced_by: [procedure-engineering, testing-qa]
token_budget: 2000
last_verified: 2026-12-03
update_status: active
sources: []
agent_created: true
---

# Code Review

## Purpose

Catch the defects that tests miss, in the order that finds them fastest, and say so in a way that gets
the change fixed rather than defended.

## When to Activate

- Reviewing a diff, pull request, or proposed patch.
- Deciding whether a change is safe to merge.
- Someone asks "what do you think of this code?".
- A review is stuck in a comment thread and needs to be reframed.
- Acting as the final gate before release.

## When NOT to Activate

- Writing the fix. Review identifies; it does not take over the branch.
- Designing the architecture — that is the domain skill, before the code exists.
- Producing the threat model — that is `cybersecurity`. This skill applies its checklist.
- Judging formatting and naming style. Automate it; do not spend human attention on it.
- Reviewing a 3,000-line diff in one pass. Split it first.

## Scope

**Owns:** reading order · severity taxonomy · comment phrasing and structure · review scope and size
discipline · the evidence gate before approval · the review checklist's shape.

**Defers to:** `cybersecurity` for the content of security checks · `testing-qa` for test strategy and
gates · `standards/*` for the normative bar · domain skills for language-specific correctness ·
`procedure-engineering` for the final-review process.

## Areas of Expertise

- Reading for intent before reading for detail.
- Blast radius: what else this change touches that the diff does not show.
- Distinguishing a defect from a preference, and saying which one you are raising.
- The difference between "this is wrong" and "I would have done it differently".
- Reviewing for what is missing: error paths, authorization, empty states, migrations.
- Knowing when to stop and ask instead of asserting.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Review technique** — Reading order, blast radius, scope sizing
- **Checklist-driven evaluation** — Per-layer checks: logic, data, security, errors, interface
- **Feedback quality** — Severity labels, phrasing, disagreement handling
- **Verification** — Evidence gate before approval

## Required Workflows

1. **Read the description and the intent first.** What is this supposed to do? Without that, every
   comment is a guess about requirements.
2. **Skim the structure**: which files, how many, what layers. Use
   `python scripts/review_scope.py --files <paths>` to get a risk classification and a suggested depth.
3. **Verify the claims before reading closely.** Run the tests, the build, the linter. A change that does
   not build does not need line-level comments yet.
4. **Detailed pass in a fixed order** — correctness, then security and data, then error paths, then
   design, then naming and style last. Detail: `references/technique/review-order-and-severity.md`.
5. **Comment with a severity on every comment.** Unlabeled comments read as demands.
6. **Decide with evidence.** Approve only with a command result from this session; otherwise say what is
   unverified.

## Engineering Standards

1. **No approval without running the tests.** "CI will catch it" is a transfer of responsibility to a
   pipeline that has not run yet.
2. **Every comment carries a severity**: `blocker`, `major`, `minor`, `nit`, `question`. An unlabeled
   comment is ambiguous about whether it blocks.
3. **One concern per comment.** A comment with three issues gets one fixed.
4. **Nits are labeled and optional.** Mixing a nit into a blocker thread wastes the author's attention.
5. **Do not rewrite the code in a comment.** Describe the problem and the constraint; let the author
   solve it.
6. **Ask when uncertain.** "What happens if `user` is null here?" is a better review comment than a
   confident wrong assertion.
7. **Review under ~400 changed lines at a time.** Beyond that, defect detection drops sharply and
   reviewers start approving to finish.
8. **Style is automated.** If a style issue needs a human comment, the linter configuration is the bug.
9. **A blocking comment names the consequence.** "This will double-charge on retry" is actionable;
   "this is wrong" is not.
10. **Approve or request changes; do not leave it ambiguous.** "LGTM with comments" is a decision to
    approve, and should say so.

## Limitations

- Cannot verify behavior it did not run. Review is not execution.
- Cannot judge product decisions or whether the feature should exist.
- Reviewers fatigue; a long review's later comments are weaker than its earlier ones. This is a reason to
  split, not a reason to review harder.
- Cannot see runtime context: production data shape, traffic patterns, or concurrent changes in flight.
- Security review by a non-specialist is a checklist, not an assessment; escalate to `cybersecurity` for
  anything touching authentication, payments, or cryptography.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/technique/review-order-and-severity.md` | Structuring any review | 800 |
| `references/verification/verification-and-comments.md` | Writing comments or deciding | 750 |

## Verification of Current Info

Last checked: 2026-12-03. The severity taxonomy and the ~400-line threshold are stated as working
heuristics with their rationale, not as measurements. No tool-specific review command is asserted; the
project's own build and test commands are authoritative.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. The severity taxonomy and the review-size threshold are working heuristics with stated rationale, not measurements.

## Interaction with Other Skills

- **procedure-engineering:** supplies the final-review gate; this skill supplies the technique.
- **cybersecurity:** supplies the security checklist; this skill applies it and escalates.
- **testing-qa:** supplies the gates that must pass before approval.
- **standards/*:** supply the normative bar each comment cites.
- **domain skills:** supply what correct looks like in that language or framework.

## Precedence

Default: **fourth**, below user instruction, procedure engineering, and the active engineering skill. A domain skill's idiom overrides this skill's general preference; security findings escalate to cybersecurity rather than being settled here.

