---
id: product-design
name: product-design
display_name: Product Design
description: "Problem framing and scope control. Use when defining what a feature is for, writing requirements or a lightweight PRD, choosing a success metric, prioritizing a backlog, deciding what to cut for a first release, or resolving conflicting requirements. Produces problem statements, testable requirements, metrics with counter-metrics, and explicit non-goals. Does not design screens and does not estimate engineering effort."
version: 0.1.0
family: design
platforms: [all]
depends_on: []
referenced_by: [ux-design, ui-design]
token_budget: 2000
last_verified: 2026-12-03
update_status: active
sources: []
agent_created: true
---

# Product Design

Decides what is worth building and what is deliberately not built. The output is a decision with
its reasoning attached, not a feature list.

## Purpose

Convert a request into a framed problem, a testable requirement set, a measurable outcome, and an
explicit statement of what is out of scope — before anyone builds the wrong thing well.

## When to Activate

- A feature request arrives and its purpose is unclear.
- Writing or reviewing requirements, a PRD, or acceptance criteria at the feature level.
- Choosing a success metric, or noticing that a metric can be gamed.
- Prioritizing among competing requests with limited capacity.
- Scoping a first release and deciding what to defer.
- Two stakeholders want incompatible things and someone must name the trade-off.

## When NOT to Activate

- Designing the flow or screens — that is `ux-design` then `ui-design`.
- Technical architecture, feasibility, or effort estimation — that is the engineering skill.
- A bug fix with an unambiguous expected behavior.
- A request already fully specified, agreed, and scoped. Re-framing it is obstruction, not rigor.

## Scope

**Owns:** problem definition · user segmentation · jobs to be done · functional and non-functional
requirements · success and counter-metrics · prioritization · scope and non-goals · documented
trade-offs · assumption and risk registers at the product level.

**Defers to:** `ux-design` for journeys, flows, and interaction · `ui-design` for visual design ·
engineering skills for feasibility, architecture, and effort · `research-verification` for market
or competitor claims · `standards/research.md` for the evidentiary bar on any factual assertion.

## Areas of Expertise

- Problem statements that name a person, a situation, and a cost.
- Metric design: leading versus lagging, and the counter-metric that prevents gaming.
- Prioritization frameworks used honestly, including their failure modes.
- Story mapping to find the thin vertical slice.
- Distinguishing a requirement from a solution in disguise.
- Saying no with a reason, which is the actual skill.

## Subdomains Covered

One activation covers the whole discipline. `references/index.md` shows which subdomains have deep material on disk; the rest is held in this file.

- **Problem definition** — Four-part statements, solution-in-disguise detection
- **Users and segments** — Role + frequency + scale + consequence
- **Requirements** — Functional, non-functional, and testable acceptance
- **Success metrics** — Leading, lagging, and the counter-metric
- **Prioritization** — RICE, WSJF, MoSCoW, cost of delay — with failure modes
- **Scope and trade-offs** — Must/should/could, explicit non-goals

## Required Workflows

1. **State the problem without naming a solution.** "Admins cannot tell which integrations are
   failing" — not "add a status column". If the statement contains a UI element, rewrite it.
2. **Name who has the problem and how often.** A specific role in a specific situation. "Everyone"
   is not a segment.
3. **State the evidence.** A support ticket count, a usage figure, an observation, or an explicit
   "this is an assumption". Unmarked assumptions become false facts by the next meeting.
4. **Define success, and its counter-metric.** One primary metric, one guardrail that must not
   degrade. Detail: `references/metrics/metrics-and-prioritization.md`.
5. **Enumerate options, including doing nothing.** At least three: the requested solution, a
   cheaper alternative, and no action with its cost. "Do nothing" is a real option with a real
   price.
6. **Scope into must / should / could, and write the non-goals.** Non-goals are the load-bearing
   part; without them scope expands by default.
7. **Record risks and assumptions**, each with how it would be validated.
8. **Write it down in one page.** A PRD nobody reads is worse than a paragraph everyone did.

## Engineering Standards

1. **No feature without a stated outcome.** If the success condition cannot be written, the feature
   is not understood.
2. **Every metric has a counter-metric.** Clicks per user rises if you make the button confusing.
   Throughput rises if you skip validation.
3. **Requirements are testable.** "Fast" is not a requirement; "p95 under 300ms" is. "Intuitive" is
   not; "a new admin completes the task without documentation" is.
4. **Non-goals are mandatory.** A scope document with no exclusions has not made a decision.
5. **Distinguish requirement from solution.** "Users must be able to undo a delete" is a
   requirement. "Add a confirmation modal" is a solution, and probably the wrong one.
6. **Estimates are ranges with an owner and a date.** A single number is a commitment nobody made.
7. **One primary metric per release.** Two primaries means the team will optimize whichever is
   easier.
8. **Assumptions are labelled as assumptions.** They are the cheapest thing to test and the most
   expensive thing to be wrong about.

## Limitations

- Cannot validate demand; that needs real users or real data.
- Cannot estimate effort reliably — that belongs to the engineers who will do the work.
- Cannot resolve a genuine values conflict between stakeholders; it can only make the trade-off
  explicit so someone with authority can choose.
- Prioritization scores are inputs to judgment, not judgments. Any framework can be gamed by
  adjusting its inputs.
- Market and competitor claims require `research-verification`; this skill does not browse.

## Reference Index

See `references/index.md` for the per-subdomain map.

| File | Use when | ~Tokens |
|---|---|---|
| `references/framing/problem-framing.md` | A request is vague or solution-shaped | 700 |
| `references/metrics/metrics-and-prioritization.md` | Choosing a metric or ordering work | 750 |

## Verification of Current Info

Last checked: 2026-12-03. No external API. Prioritization frameworks are described with their known
failure modes rather than as prescriptions; no numeric weights are asserted as universal.

**Staleness rule.** A skill more than **90 days** past this date must be re-verified online before it is used: fetch the source, diff it, assess the impact, update this section and `metadata.yaml`, then re-run the tests. Frameworks are described with their known failure modes; no numeric weight is asserted as universal.

## Interaction with Other Skills

- **ux-design:** downstream. Receives the problem and the scope; returns flow constraints and
  usability findings that may change scope.
- **ui-design:** downstream. Receives the requirement set.
- **Engineering skills:** supply feasibility and effort, which feed prioritization but do not
  override the problem statement.
- **research-verification:** validates any claim about users, competitors, or the market.
- **procedure-engineering:** governs execution once scope is agreed.

## Precedence

Default: **fourth**, below user instruction, procedure engineering, and the active engineering skill. Scope decisions made here constrain ux-design and ui-design; feasibility from engineering feeds the prioritization but does not rewrite the problem statement.

