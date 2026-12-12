---
name: statistics
lucid: domain
description: |
  Statistics foundations: probability, distributions, sampling, estimation and inference, regression, experiments, sample size and statistical power, and correlation versus causation. Use when judging whether numbers support a claim, designing a test, or reading someone else's analysis. Not for: product measurement and A/B decisions (analytics), ML model evaluation (machine-learning), or arithmetic in code (programming).
agent_created: true
---

# Statistics

A domain is one aspect of the craft. It holds no answers of its own — it divides into
components, and each component carries principles and knowledge.

## Components (7)

| Component | Principles | Knowledge |
|---|---|---|
| [Probability](Probability/Probability.md) | 3 | 2 |
| [Distributions](Distributions/Distributions.md) | 3 | 2 |
| [Sampling](Sampling/Sampling.md) | 3 | 2 |
| [Inference](Inference/Inference.md) | 3 | 2 |
| [Regression](Regression/Regression.md) | 3 | 2 |
| [Experiments](Experiments/Experiments.md) | 3 | 3 |
| [Causation](Causation/Causation.md) | 3 | 2 |

## How to use this skill

First, open the domain's core principle, [Default](Default.md), tagged `priority: consult`. It is the only core principle in this domain and governs choices left open: name the default, refuse it and its well-known opposite, and move toward a fact of this case. Where the standard method's assumptions hold, it passes silently.

Keep routing active: if you have not routed yet this session, summon the CLI with the `lucid-cli` skill. When the aspect of the work changes, run `lucid route "<new aspect>" --session <id>` (one stable id per session) and load the promoted domain's core principle and matched component before continuing. The CLI is the router.

Name the component the task is in, then open it — the component, not the whole skill.
Its principles are advisory guides: weigh each seriously against the case, and break one deliberately when the case demands it — the domain's core principle above governs. Open the knowledge only when a principle is
not enough: Standards first, then Practitioner when a standard does not cover the case.
A bend in a component is a category of situation where the standard fails, and it names the
practitioner note that resolves it.
