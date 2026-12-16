---
name: code-review
lucid: domain
agent_created: true
description: |
  Code review: authoring, feedback, reading, risky changes, scope, size and test review. MANDATORY: consult before sending or reviewing a change. Trigger immediately for: pull request, diff review, reviewer feedback, change scope, change size, test assertions, author self-review, comment tone, risky changes. DO NOT trigger for: writing code (programming), architecture design (architecture), test strategy (qa-testing).
---

code-review | laws per component | guide lookup: lucid guide show code-review/<id>
RULE: Name the default answer, name its opposite, then move to the third answer that comes from a fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason.

COMPONENTS
Author: Attention Budget, Diff Scope, Unanswered Comments, Self-Review First
Feedback: Comment's Reason, Hanlon's Razor, Reasoning Shown, Actionable Ask
Reading: Artefact First, Risk Order, Tests Read
Risky Changes: Dangerous Property, Upgrade Risk, State and Money First
Scope: Correct Scope, Dimensions, Mechanical Changes
Size: Cognitive Load, Splitting, Change Size Budget
Test Review: Assertions, Guard Tests, Snapshot Cost

GUIDES
author/self-review-first = Self-review before asking for review
feedback/comments-with-reason = Every review comment states its reason
reading/artefact-first = Review the artefact, read the tests, go in risk order
risky-changes/state-and-money-first = Review state, money and dangerous properties with extra care
scope/correct-scope = Review in scope; dimensions in order
size/cognitive-load-budget = Respect cognitive load; split changes; keep a size budget
test-review/assertions-guard-tests = Assert on outcomes; guard risky code; avoid snapshot cost

PAYLOADS
lucid laws code-review/<Component>  ->  law lines (Name | law | why | do | break | guides | src)
lucid guide show code-review/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC
lucid guide search "<job>"  ->  guide ids
